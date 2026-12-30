"""Check a single active card's evidence before handing work to the next role.

This never issues a verdict. Reviewers inspect and sign the actual input to
their own stage. Each later verdict references the preceding verdict's hash.
"""
import argparse
import hashlib
import json
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1] / "art-review"
STAGES = {
    "pose": ("pose.md", "anatomy", ("support", "torso", "reach", "hands", "projection")),
    "figure": ("figure.json", "anatomy", ("support", "torso", "arms", "hands", "legs", "camera")),
    "drawing": ("construction.png", "anatomy", ("support", "torso", "arms", "hands", "legs", "camera")),
    "design": ("model.png", "identity", ("proportions", "costume", "equipment", "expression")),
    "paint": ("study.png", "style", ("overall_match", "edges", "values", "palette", "brushwork")),
}
BEFORE = dict(zip(("construct", "draw", "dress", "study", "render"), STAGES))


class Held(ValueError):
    pass


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def load(path):
    data = json.loads(path.read_text(encoding="utf-8-sig"))
    if not isinstance(data, dict):
        raise Held(f"Invalid record in {path.name}")
    return data


def require(subject, action, root=ROOT):
    job = load(root / "current-card.json")
    if subject != job.get("subject"):
        raise Held(f"Only {job.get('subject')} is active")
    return verify(job, subject, action, root)


def decision(review, subject, stage, reviewer, source, previous, items):
    if (review.get("subject") != subject or review.get("stage") != stage
            or review.get("reviewer") != reviewer
            or str(review.get("sha256")).lower() != source
            or review.get("previous") != previous):
        raise Held(f"Stale or mismatched {stage} evidence")
    if (review.get("approved") is not True or review.get("veto") is not False
            or review.get("blocking") != [] or review.get("uncertainties") != []):
        raise Held(f"{stage} has an unresolved finding")
    if not isinstance(review.get("checks"), dict):
        raise Held(f"Missing {stage} observations")
    for item in items:
        check = review["checks"].get(item)
        if not isinstance(check, dict):
            raise Held(f"Malformed {stage}.{item}")
        score = check.get("score")
        if (type(score) not in (float, int) or not 9 <= score <= 10
                or any(not isinstance(check.get(k), str) or not check[k].strip()
                       for k in ("reference", "observed"))):
            raise Held(f"{stage}.{item} needs individual evidence and at least 9")


def verify(job, subject, action, root=ROOT):
    """Also verify archived decisions after the director advances to a new card."""
    if job.get("subject") != subject:
        raise Held("Mismatched subject")
    folder = (root / job["folder"]).resolve()
    if root.resolve() not in folder.parents or folder.parent.name != subject:
        raise Held("Mismatched review folder")
    previous = None
    seats = {" ".join(job["author"].casefold().split())}
    for key in ("model_artist", "silhouette"):
        if not isinstance(job.get(key), str) or not job[key].strip():
            raise Held(f"Missing {key} assignment")
    seats.add(" ".join(job["model_artist"].casefold().split()))
    seats.update(" ".join(person.casefold().split()) for person in job.get("layer_artists", []))
    if job.get("lead"):
        lead = " ".join(job["lead"].casefold().split())
        if lead in seats:
            raise Held("Lead must be independent of the artists")
        seats.add(lead)
    if "" in seats:
        raise Held("An identified author is required")
    seen = set()
    reviewers = {}
    for stage, (filename, role, items) in STAGES.items():
        path = folder / (stage + "-review.json")
        reviewer = job.get(role)
        if not reviewer or not reviewer.strip():
            raise Held(f"Missing {role} reviewer")
        if role not in reviewers:
            identity = " ".join(reviewer.casefold().split())
            if identity in seats:
                raise Held("Independent reviewer required")
            seats.add(identity)
            reviewers[role] = reviewer
        if not path.is_file() or not (folder / filename).is_file():
            raise Held(f"Missing {stage} evidence for {subject}")
        review = load(path)
        source = digest(folder / filename)
        if source in seen:
            raise Held(f"{stage} repeats a previous submission")
        seen.add(source)
        decision(review, subject, stage, reviewer, source, previous, items)
        if stage == "figure":
            geometry = load(folder / filename)
            if (geometry.get("subject") != subject or geometry.get("pose_review") != previous
                    or geometry.get("author") != job["author"]):
                raise Held("Figure was built from another pose or author")
        if stage in ("drawing", "design"):
            if stage == "drawing":
                second, other = "silhouette", job["silhouette"]
                checks = ("hands", "silhouette", "balance")
                name = " ".join(other.casefold().split())
                if not name or name in seats:
                    raise Held("Silhouette review needs a separate reviewer")
                seats.add(name)
            else:
                second, other = "alignment", job["anatomy"]
                checks = ("support", "torso", "arms", "hands", "legs", "camera")
            parallel = folder / (second + "-review.json")
            if not parallel.is_file():
                raise Held(f"Missing {second} review")
            decision(load(parallel), subject, second, other, source, previous, checks)
            if stage == "drawing" and "construction_window" in job:
                window = job["construction_window"]
                if window != [480, 180, 1024, 1536]:
                    raise Held("Unexpected camera window")
                nested = digest(folder / "window.png")
                for report in (review, load(parallel)):
                    if report.get("window_sha256") != nested or report.get("window") != window:
                        raise Held("Missing or changed construction window")
            previous = hashlib.sha256((digest(path) + digest(parallel)).encode()).hexdigest()
        elif stage == "paint":
            # A fresh panel must judge a fresh submission. A change of specialty
            # or a new construction folder does not reset the card's history.
            panel = {" ".join(job.get(key, "").casefold().split())
                     for key in ("style", "study-anatomy", "study-identity")
                     if isinstance(job.get(key), str)}
            for record in folder.parent.rglob("*-review.json"):
                if record.parent == folder or record.name not in {
                        "paint-review.json", "study-anatomy-review.json",
                        "study-identity-review.json"}:
                    continue
                past = load(record)
                if past.get("subject") != subject:
                    continue
                if source == str(past.get("sha256")).lower():
                    raise Held("Previously reviewed painting requires a new submission")
                if " ".join(past["reviewer"].casefold().split()) in panel:
                    raise Held("A prior paint panel member cannot judge this card again")
            stamps = [digest(path)]
            for second, prior in (("study-anatomy", "figure"), ("study-identity", "design")):
                _, seat, checks = STAGES[prior]
                parallel = folder / (second + "-review.json")
                if not parallel.is_file():
                    raise Held(f"Missing {second} review")
                reader = job.get(second)
                if not isinstance(reader, str) or not reader.strip():
                    raise Held(f"Missing {second} director")
                name = " ".join(reader.casefold().split())
                if name in seats:
                    raise Held(f"{second} needs a fresh independent director")
                seats.add(name)
                decision(load(parallel), subject, second, reader, source, previous, checks)
                stamps.append(digest(parallel))
            previous = hashlib.sha256("".join(stamps).encode()).hexdigest()
        else:
            previous = digest(path)
        if stage == BEFORE[action]:
            return folder, previous
    raise Held("Unknown handoff")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("subject")
    parser.add_argument("action", choices=BEFORE)
    args = parser.parse_args()
    try:
        folder, stamp = require(args.subject, args.action)
    except (OSError, KeyError, ValueError, TypeError, AttributeError) as exc:
        parser.exit(1, f"Held. {exc}\n")
    print(json.dumps(dict(subject=args.subject, action=args.action, previous=stamp, folder=str(folder))))
