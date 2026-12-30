import json
from pathlib import Path
import tempfile
import unittest

from figure_review import CRITERIA, SPECIALTIES, panel_issues, review_issues


class FigureReviewTests(unittest.TestCase):
    def setUp(self):
        self.crop = [0, 116, 1024, 1536]
        self.sha = "ed" * 32
        self.record = {
            "reviewer": "Separate reviewer",
            "sha256": self.sha.upper(),
            "frame": self.crop.copy(),
            "scores": dict.fromkeys(CRITERIA, 9),
            "blocking": [],
            "proceed": True,
        }

    def issues(self, **changes):
        return review_issues({**self.record, **changes}, self.sha, self.crop, "Game director")

    def test_nine_in_every_category_clears_the_intermediate_check(self):
        self.assertEqual(self.issues(), [])

    def test_other_tens_cannot_offset_one_low_or_absent_score(self):
        for name in CRITERIA:
            scores = dict.fromkeys(CRITERIA, 10)
            for value in (8.99, 11, True, "10", None, float("nan")):
                with self.subTest(category=name, value=value):
                    scores[name] = value
                    self.assertTrue(self.issues(scores=scores))
            del scores[name]
            self.assertTrue(self.issues(scores=scores))

    def test_anatomical_veto_overrides_scores(self):
        self.assertTrue(self.issues(scores=dict.fromkeys(CRITERIA, 10),
                                    blocking=["Upper arm cannot be traced"]))
        self.assertTrue(self.issues(scores=dict.fromkeys(CRITERIA, 10), anatomy_veto=True))
        self.assertTrue(self.issues(proceed=False))
        self.assertTrue(self.issues(blocking=None))

    def test_evidence_and_independence(self):
        self.assertTrue(review_issues(None, self.sha, self.crop, "Artist"))
        self.assertTrue(self.issues(sha256="dc" * 32))
        self.assertTrue(self.issues(frame=[0, 115, 1024, 1536]))
        self.assertTrue(self.issues(reviewer=" GAME    director "))
        self.assertTrue(self.issues(reviewer=""))

    def test_permission_to_refine_is_not_a_release_decision(self):
        entry = {**self.record, "scores": dict.fromkeys(CRITERIA, 10)}
        def final():
            return review_issues(entry, self.sha, self.crop, "Game director", final=True)
        self.assertTrue(final())
        entry["final_approved"] = False
        self.assertTrue(final())
        entry["final_approved"] = True
        self.assertEqual(final(), [])
        for name in CRITERIA:
            with self.subTest(category=name):
                entry["scores"][name] = 9
                self.assertEqual(final(), [])
                entry["scores"][name] = 8.99
                self.assertTrue(final())
                entry["scores"][name] = 10


class SpecialistTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.folder = Path(tmp.name) / "revision"
        self.folder.mkdir()
        self.args = ("TestMove", "aa"*32, "bb"*32, [0, 10, 900, 1330], "Lead", "Artist")
        self.reports = {}
        for role, criteria in SPECIALTIES.items():
            self.reports[role] = dict(
                role=role, reviewer="Examiner " + role, subject=self.args[0],
                revision=self.args[1], sha256=self.args[2], frame=self.args[3],
                approved=True, blocking=[], veto=False, uncertainties=[],
                checks={key: dict(score=10, reference=key+" original", observed=key+" current")
                        for key in criteria})
            self.check(role, False)

    def check(self, role, /, run=True, **changes):
        (self.folder / (role+".json")).write_text(
            json.dumps({**self.reports[role], **changes}), encoding="utf8")
        if run:
            self.assertTrue(panel_issues(self.folder, *self.args))

    def test_distinct_complete_panel(self):
        self.assertEqual(panel_issues(self.folder, *self.args), [])

    def test_nines_pass_only_with_explicit_approval(self):
        for role in SPECIALTIES:
            for evidence in self.reports[role]["checks"].values():
                evidence["score"] = 9
            self.check(role, False)
        self.assertEqual(panel_issues(self.folder, *self.args), [])
        self.check("identity", approved=False)
        self.check("identity", veto=True)

    def test_every_seat_has_a_veto(self):
        for role in SPECIALTIES:
            for change in (dict(veto=True), dict(approved=False), dict(uncertainties=["hidden"]),
                           dict(blocking=["stiff"]), dict(subject="Else"), dict(revision="old"),
                           dict(sha256="older"), dict(frame=[1,10,900,1330]), dict(role="other")):
                with self.subTest(role=role, change=change):
                    self.check(role, **change)
            self.check(role, False)
            path = self.folder / (role+".json")
            path.unlink()
            self.assertTrue(panel_issues(self.folder, *self.args))
            path.write_text("{", encoding="utf8")
            self.assertTrue(panel_issues(self.folder, *self.args))
            self.check(role, False)

    def test_independent_identities(self):
        for name in (" LEAD ", "artist", "  examiner   ANATOMY ", "Examiner identity", ""):
            self.check("style", reviewer=name)

    def test_no_production_or_prior_revision_seats(self):
        for job in ({"layer_artists": ["Examiner style"]},
                    {"study-anatomy": "examiner IDENTITY"}):
            self.assertTrue(panel_issues(self.folder, *self.args, production=job))
        previous = self.folder.parent / "previous"
        previous.mkdir()
        (previous / "identity.json").write_text(json.dumps(self.reports["anatomy"]))
        self.assertIn("anatomy reviewer missing or reused", panel_issues(self.folder, *self.args))

    def test_no_averaging_or_recycled_comparisons(self):
        for role, keys in SPECIALTIES.items():
            entries = self.reports[role]["checks"]
            for key in keys:
                for change in (dict(score=8.99), dict(score=10.01), dict(score="9"),
                               dict(observed=" "), dict(reference=None)):
                    self.check(role, checks={**entries, key: {**entries[key], **change}})
            self.check(role, checks={**entries, keys[1]: entries[keys[0]]})
            self.check(role, False)


if __name__ == "__main__":
    unittest.main()
