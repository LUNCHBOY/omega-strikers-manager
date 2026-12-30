"""Build the offline card browser and verify its original source files.

Run from any directory with Python 3 and Pillow. Use --update-sources only
after comparing revised action illustrations against the design handoff.
"""
import argparse
import hashlib
import json
import re
from pathlib import Path
import sys
from PIL import Image
from figure_review import panel_issues, review_issues, passing_score
from art_stages import require, verify

root = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--candidate", nargs=2, metavar=("CARD_ID", "PNG"),
                    help="Identify a staged portrait for blind reviews without changing the game")
parser.add_argument("--frame", nargs=4, type=int, metavar=("LEFT", "TOP", "RIGHT", "BOTTOM"))
parser.add_argument("--check-panel", nargs=2, metavar=("ARTIST", "DIRECTOR"),
                    help="Validate specialist decisions on a staged candidate before installation")
parser.add_argument("--no-figure", action="store_true", help="Use object checks on a common card")
parser.add_argument("--update-sources", action="store_true")
parser.add_argument("--check-release", action="store_true")
parser.add_argument("--revisions", action="store_true")
args = parser.parse_args()
if (args.frame or args.check_panel) and not args.candidate:
    parser.error("--frame and --check-panel require --candidate")
if args.no_figure and not args.check_panel:
    parser.error("--no-figure requires --check-panel")
if args.candidate and (args.update_sources or args.check_release or args.revisions):
    parser.error("Candidate inspection must run separately")
ui = root / "assets/ui"
frames = json.loads((ui / "plays/frames.json").read_text())
waiting = json.loads((ui / "plays/pending.json").read_text())
notes = json.loads((root / "docs/ART-NOTES.json").read_text(encoding="utf-8"))
reviews = json.loads((root / "docs/ART-REVIEWS.json").read_text(encoding="utf-8"))
decisions = json.loads((root / "docs/FIGURE-DECISIONS.json").read_text(encoding="utf-8-sig"))
withdrawals = json.loads((root / "docs/WITHDRAWN-ART.json").read_text(encoding="utf-8"))
withdrawn = {record["sha256"].lower() for records in withdrawals.values() for record in records}
if (notes.keys() | reviews.keys()) - frames.keys():
    raise ValueError("Review for unknown play")
if any(not isinstance(note, str) or not note.strip() for note in notes.values()):
    raise ValueError("Empty revision note")
cards = json.loads((root / "assets/data/cards.json").read_text(encoding="utf-8-sig"))
by_id = {card["id"]: card for card in cards}
if (set(frames) | set(waiting) != {card["id"] for card in cards}
        or set(frames) & set(waiting) or len(waiting) + len(frames) != len(cards)
        or len(set(map(tuple, frames.values()))) != len(frames)):
    raise ValueError("A play must have a unique illustration or be listed once as pending")

# Full portraits and design originals must stay out of the card pipeline,
# even if renamed to look like a production atlas.
reference_files = [ui / "season/ensemble.png", root / "docs/references/running.png",
                   *(ui / "busts_hd").glob("*.png"),
                   *(ui / "plays").glob("*.jpg")]
reference_hash = {"../" + p.relative_to(root).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest()
                  for p in reference_files}
forbidden = set(reference_hash.values())


def signed_off(cid, digest, is_striker, art_hash):
    if cid in notes:
        return False
    entry = reviews.get(cid, {})
    depicts_figure = is_striker or any(entry.get(role, {}).get("depicts_figure", True)
                                       for role in ("director", "independent"))
    if depicts_figure:
        try:
            production = entry.get("production", {})
            _, approval = verify(production, cid, "render")
            if production.get("lead") != entry.get("director", {}).get("name"):
                return False
            if approval != entry.get("render_authorization"):
                return False
        except (OSError, AttributeError, KeyError, TypeError, ValueError) as exc:
            if not args.revisions:
                print(f"{cid} pre-render review incomplete. {exc}", file=sys.stderr)
            return False
    problems = review_issues(decisions.get(cid), art_hash, frames[cid][1:],
                             entry.get("director", {}).get("name", ""),
                             final=True, depicts_figure=depicts_figure)
    problems.extend(panel_issues(root / "art-review" / "panels" / cid / digest,
                                 cid, digest, art_hash, frames[cid][1:],
                                 entry.get("director", {}).get("name"), entry.get("artist"),
                                 depicts_figure=depicts_figure, production=entry.get("production")))
    if problems:
        if not args.revisions:
            print(f"{cid} held by independent review. " + ", ".join(problems), file=sys.stderr)
        return False
    if entry.get("revision") != digest:
        return False
    reviewers = {" ".join(entry["artist"].casefold().split())}
    for role in ("director", "independent"):
        review = entry.get(role, {})
        if review.get("approved") is not True or review.get("blocking") != []:
            return False
        if str(review.get("sha256", "")).lower() != art_hash:
            return False
        scores = review.get("scores")
        required = ["execution", "style"]
        fields = ["name", "anatomy", "equipment", "acting", "finish", "card_size"]
        if depicts_figure:
            required.extend(["anatomy", "character_fidelity"])
            fields.extend(["balance", "movement"])
        if not isinstance(scores, dict) or any(not passing_score(scores.get(key)) for key in required):
            return False
        for field in fields:
            if not isinstance(review.get(field), str) or not review[field].strip():
                return False
        reviewers.add(" ".join(review["name"].casefold().split()))
    return len(reviewers) == 3

sources = {}
rectangles = {}
groups = {}
for card in cards:
    striker = card.get("striker_hint")
    name = {"AiMi": "Ai.Mi", "Drekar": "Drek'ar"}.get(striker, striker)
    group = name or ("Coach" if card["origin"] == "Coach" else "Universal")
    prefix = striker.lower() + "_" if striker else "common"
    model = goal = None
    if striker:
        suffix = "concept_turnaround" if striker == "Rasmus" else "concept"
        ref = ui / "plays" / f"{prefix}{suffix}.jpg"
        if not ref.is_file():
            raise ValueError(f"Missing comparison model {ref}")
        model = "../" + ref.relative_to(root).as_posix()
        painting = ui / "plays" / f"{prefix}goal.jpg"
        if not painting.is_file():
            painting = ui / "busts_hd" / f"{striker.lower()}.png"
        if not painting.is_file():
            raise ValueError(f"Missing secondary reference {painting}")
        goal = "../" + painting.relative_to(root).as_posix()
    if card["id"] in waiting:
        category = card["category"].removesuffix("Play").removesuffix("Tactic").lower()
        icon = re.sub(r"(?<!^)(?=[A-Z])", "_", card["id"]).lower()
        path = ui / "art/cards" / f"{icon}.png"
        if not path.is_file():
            path = ui / "icons" / f"cat_{category}.png"
        if not path.is_file():
            raise ValueError(f"Missing fallback icon for {card['id']}")
        groups.setdefault(group, []).append([card["name"], "../" + path.relative_to(root).as_posix(),
                                             2, 1, 0, 0, 2, 1, model, goal, None, card["id"]])
        continue
    src, x, y, r, b = frames[card["id"]]
    if (not src.startswith(prefix) or not src.endswith("_actions.png")
            or Path(src).name != src or not src.isascii()):
        raise ValueError(f"Expected action artwork for {card['id']}, got {src}")
    if src not in sources:
        path = ui / "plays" / src
        with Image.open(path) as image:
            if image.format != "PNG":
                raise ValueError(f"Expected PNG artwork in {src}")
            size = image.size
            image.verify()
        sources[src] = dict(path=path.relative_to(root).as_posix(), size=size,
                            sha256=hashlib.sha256(path.read_bytes()).hexdigest())
        if sources[src]["sha256"] in forbidden:
            raise ValueError(f"Design asset reused as card art in {src}")
        if sources[src]["sha256"] in withdrawn:
            raise ValueError(f"Withdrawn illustration in {src}. Rebuild the drawing before review.")
    source = sources[src]
    w, h = source["size"]
    if not all(type(v) is int for v in (x,y,r,b)) or not (0 <= x < r <= w and 0 <= y < b <= h and
            ((r - x) == 2 * (b - y) or 3 * (b - y) <= 5 * (r - x) <= 4 * (b - y))):
        raise ValueError(f"Invalid framing for {card['id']}")
    previous = rectangles.setdefault(source["sha256"], [])
    for left, top, right, bottom, other in previous:
        if x < right and y < bottom and r > left and b > top:
            raise ValueError(f"Illustrations overlap for {other} and {card['id']}")
    previous.append((x, y, r, b, card["id"]))
    url = f"../{source['path']}?v={source['sha256'][:12]}"
    groups.setdefault(group, []).append([card["name"], url, w, h, x, y, r, b, model, goal,
                                         notes.get(card["id"]), card["id"]])
unused = {p.name for p in (ui / "plays").glob("*_actions.png")} - sources.keys()
if unused:
    raise ValueError(f"Unassigned illustration files in the game: {sorted(unused)}")
manifest = root / "docs/ART-SOURCES.json"
content = json.dumps(sources, indent=2, sort_keys=True) + "\n"
if args.update_sources:
    manifest.write_text(content, encoding="utf-8")
elif manifest.read_text(encoding="utf-8") != content:
    raise ValueError("Source inventory changed. Check the originals before updating.")
data = sorted(groups.items(), key=lambda item: item[0] in ("Universal", "Coach"))
template = Path(__file__).with_name("playbook.html").read_text(encoding="utf-8")
acting = {}
for line in (root / "docs/ACTING.md").read_text(encoding="utf-8").splitlines():
    entry = re.fullmatch(r"\| \[([^]]+)\]\((https://omegastrikers\.wiki\.gg/wiki/[^)]+)\) \| (.+) \|", line)
    if entry:
        name, url, note = entry.groups()
        if name in acting:
            raise ValueError(f"Duplicate acting direction for {name}")
        acting[name] = [url, note]
if set(acting) != set(groups) - {"Coach", "Universal"}:
    raise ValueError("Every striker needs a biography and acting direction")


def revision_for(cid, group, row, sha, frame):
    refs = [reference_hash[path] for path in row[8:10] if path]
    refs.extend(reference_hash[path] for path in ("../docs/references/running.png",
                                                  "../assets/ui/season/ensemble.png"))
    identity = [by_id[cid], frame, sha, refs, acting.get(group)]
    return hashlib.sha256(json.dumps(identity, sort_keys=True).encode()).hexdigest()


if args.candidate:
    cid, filename = args.candidate
    if cid not in by_id:
        parser.error("Unknown card")
    try:
        require(cid, "render")
    except (OSError, AttributeError, KeyError, TypeError, ValueError) as exc:
        parser.error(f"Pre-render review incomplete. {exc}")
    sha = hashlib.sha256(Path(filename).read_bytes()).hexdigest()
    if sha in forbidden | withdrawn:
        parser.error("Withdrawn drawing or design reference cannot enter review")
    with Image.open(filename) as image:
        width, height = image.size
        frame = args.frame or [0, 0, width, height]
        l, t, r, b = frame
        if (image.format != "PNG" or image.is_animated or not
                (0 <= l < r <= width and 0 <= t < b <= height
                 and 3 * (b - t) <= 5 * (r - l) <= 4 * (b - t))):
            parser.error("Expected a single PNG with a valid portrait frame")
        image.verify()
    group, row = next((g, row) for g, rows in data for row in rows if row[-1] == cid)
    digest = revision_for(cid, group, row, sha, frame)
    if args.check_panel:
        if args.no_figure and group in acting:
            parser.error("Striker cards require figure review")
        artist, director = args.check_panel
        failures = panel_issues(root / "art-review" / "panels" / cid / digest,
                                cid, digest, sha, frame, director, artist,
                                depicts_figure=not args.no_figure,
                                production=json.loads((root / "art-review/current-card.json").read_text(encoding="utf-8-sig")))
        if failures:
            sys.exit("Candidate held. " + ", ".join(failures))
    print(json.dumps(dict(subject=cid, revision=digest,
                          sha256=sha, frame=frame), indent=2))
    sys.exit(0)

pending = []
revisions = {}
for group, rows in data:
    for row in rows:
        cid = row.pop()
        if cid in waiting:
            pending.append(cid)
            row.append(None)
            continue
        source_name = frames[cid][0]
        digest = revision_for(cid, group, row, sources[source_name]["sha256"], frames[cid][1:])
        revisions[cid] = digest
        approved = signed_off(cid, digest, group in acting, sources[source_name]["sha256"])
        row.append(approved)
        if not approved:
            pending.append(cid)
if args.revisions:
    print(json.dumps(revisions, indent=2))
    sys.exit(0)
if set(frames).intersection(pending):
    sys.exit("A card in the client has an unresolved review. Return it to pending before building.")
if args.check_release and pending:
    holds = [cid for cid in pending if decisions.get(cid, {}).get("proceed") is False]
    sys.exit(f"Art release held. {len(pending)} pending cards, including "
             f"{len(holds)} held by the independent art director.")
template = template.replace("__ACTING__", json.dumps(acting, ensure_ascii=False).replace("<", "\\u003c"))
payload = json.dumps(data, ensure_ascii=False, separators=(",", ":")).replace("<", "\\u003c")
(root / "docs/PLAYBOOK.html").write_text(template.replace("__DATA__", payload), encoding="utf-8")
print(len(cards), "cards,", len(sources), "illustration files,", [(k,len(v)) for k,v in data])
