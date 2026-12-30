"""Validate review evidence. Only the reviewers can assess the actual drawings."""

import json
import unicodedata

CRITERIA = (
    "anatomy", "movement", "perspective", "identity",
    "style", "acting", "readability", "execution",
)

# All three reports are submitted independently. The aggregate record cannot
# override a specialist, even when both general reviewers give perfect scores.
SPECIALTIES = {
    "anatomy": ("support", "joint_chains", "hands_and_feet", "perspective", "movement"),
    "identity": ("age_and_proportions", "outfit", "equipment", "expression", "move"),
    "style": ("matched_scale", "edge_weight", "lost_edges", "color_planes", "brushwork"),
}
OBJECT_CHECKS = {
    "anatomy": ("construction", "contact", "scale", "perspective", "movement"),
    "identity": ("subject", "silhouette", "materials", "markings", "move"),
    "style": SPECIALTIES["style"],
}


def passing_score(value):
    """The same inclusive threshold applies to each individual decision."""
    return type(value) in (int, float) and 9 <= value <= 10


def _identity(value):
    if not isinstance(value, str):
        return ""
    return " ".join(unicodedata.normalize("NFKC", value).casefold().split())


def panel_issues(folder, card, revision, sha256, frame, director, artist, *,
                 depicts_figure=True, production=None):
    """Require three different judges and separate, concrete observations."""
    problems = []
    excluded = {_identity(director), _identity(artist)}
    if "" in excluded or len(excluded) != 2:
        problems.append("identify a separate artist and director")
    if production:
        excluded.update(_identity(production.get(k)) for k in (
            "model_artist", "author", "anatomy", "silhouette", "identity",
            "style", "study-anatomy", "study-identity", "lead"))
        excluded.update(map(_identity, production.get("layer_artists", [])))
    for role in SPECIALTIES:
        for record in folder.parent.glob(f"*/{role}.json"):
            if record.parent == folder:
                continue
            try:
                prior = json.loads(record.read_text(encoding="utf-8-sig"))
            except (OSError, ValueError):
                problems.append(f"unreadable prior {role} decision")
                continue
            if isinstance(prior, dict) and prior.get("subject") == card:
                excluded.add(_identity(prior.get("reviewer")))
    for role, checks in (SPECIALTIES if depicts_figure else OBJECT_CHECKS).items():
        try:
            report = json.loads((folder / f"{role}.json").read_text(encoding="utf-8-sig"))
        except (OSError, ValueError):
            report = None
        if not isinstance(report, dict):
            problems.append(f"{role} report missing or unreadable")
            continue
        judge = _identity(report.get("reviewer"))
        if not judge or judge in excluded:
            problems.append(f"{role} reviewer missing or reused")
        excluded.add(judge)
        if (report.get("role") != role or report.get("subject") != card
                or report.get("revision") != revision or report.get("frame") != frame
                or _identity(report.get("sha256")) != sha256.lower()):
            problems.append(f"{role} report belongs to another review or revision")
        if (report.get("approved") is not True or report.get("blocking") != []
                or report.get("uncertainties") != [] or report.get("veto") is not False):
            problems.append(f"{role} review unresolved")
        observations = report.get("checks")
        seen = set()
        for item in checks:
            evidence = observations.get(item) if isinstance(observations, dict) else None
            if not isinstance(evidence, dict) or not passing_score(evidence.get("score")):
                problems.append(f"{role}.{item} needs a score of 9 to 10")
                continue
            pair = tuple(_identity(evidence.get(k)) for k in ("reference", "observed"))
            if not all(pair) or pair[0] == pair[1] or pair in seen:
                problems.append(f"{role}.{item} lacks its own comparison")
            seen.add(pair)
    return problems


def review_issues(entry, sha256, crop, artist, *, final=False, depicts_figure=True):
    """A changed source or crop needs another visual review, even at the same size."""
    if not isinstance(entry, dict):
        return ["missing independent art direction"]
    issues = []
    reviewer = entry.get("reviewer")
    if not isinstance(reviewer, str) or not reviewer.strip():
        issues.append("missing reviewer")
    elif " ".join(reviewer.casefold().split()) == " ".join(artist.casefold().split()):
        issues.append("self review")
    if str(entry.get("sha256", "")).casefold() != sha256.casefold():
        issues.append("source changed")
    if entry.get("frame") != crop:
        issues.append("crop changed")
    if entry.get("proceed") is not True or entry.get("blocking") != []:
        issues.append("held by art director")
    if entry.get("anatomy_veto", False) is not False:
        issues.append("anatomy veto")
    if final and entry.get("final_approved") is not True:
        issues.append("no final approval from the examiner")
    scores = entry.get("scores")
    for name in CRITERIA:
        score = scores.get(name) if isinstance(scores, dict) else None
        if not passing_score(score):
            issues.append(f"{name} needs a score of 9 to 10")
    return issues
