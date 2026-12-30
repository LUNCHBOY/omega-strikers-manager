"""Only synthetic fixtures in a temporary directory. No renderer or game files."""
import json
import tempfile
import unittest
from pathlib import Path
from art_stages import Held, STAGES, BEFORE, digest, require


class Handoffs(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.folder = self.root / "TestCard" / "one"
        self.folder.mkdir(parents=True)
        self.job = dict(subject="TestCard", folder="TestCard/one", author="lead",
                        anatomy="first", identity="second", style="third",
                        silhouette="fourth", model_artist="artist")
        self.save_job()

    def save_job(self):
        (self.root / "current-card.json").write_text(json.dumps(self.job))

    def check(self, action):
        return require("TestCard", action, self.root)[1]

    def fixture(self, stage, previous=None, **updates):
        filename, role, keys = STAGES[stage]
        path = self.folder / filename
        if stage == "figure":
            path.write_text(json.dumps(dict(subject=self.job["subject"], author=self.job["author"],
                                            pose_review=previous)))
        else:
            path.write_bytes(stage.encode())
        report = dict(subject="TestCard", stage=stage, previous=previous, sha256=digest(path),
                      reviewer=self.job[role], approved=True, veto=False, blocking=[], uncertainties=[],
                      checks={k: dict(score=9, reference="fixture", observed=k) for k in keys})
        report.update(updates)
        out = self.folder / f"{stage}-review.json"
        out.write_text(json.dumps(report))
        return digest(out)

    def test_independent_stops_at_each_handoff(self):
        previous = None
        for action in ("construct", "draw"):
            stage = BEFORE[action]
            with self.assertRaises(Held):
                self.check(action)
            previous = self.fixture(stage, previous)
            self.assertEqual(previous, self.check(action))

    def test_cannot_drop_a_role_to_bypass_an_independent_review(self):
        self.fixture("pose")
        for key in ("silhouette", "model_artist"):
            saved = self.job.pop(key)
            self.save_job()
            with self.assertRaisesRegex(Held, key):
                self.check("construct")
            self.job[key] = saved
        self.job["model_artist"] = " FiRST "
        self.save_job()
        with self.assertRaisesRegex(Held, "Independent reviewer"):
            self.check("construct")

    def test_cannot_skip_pose_or_sneak_in_another_card(self):
        self.fixture("figure")
        with self.assertRaises(Held):
            self.check("draw")
        with self.assertRaises(Held):
            require("Other", "construct", self.root)

    def test_broken_chain_and_revised_source(self):
        previous = self.fixture("pose")
        self.fixture("figure", "wrong")
        with self.assertRaises(Held):
            self.check("draw")
        self.fixture("figure", previous)
        self.check("draw")
        (self.folder / "pose.md").write_text("changed")
        with self.assertRaises(Held):
            self.check("draw")

    def test_approval_tied_to_actual_pose_and_independent_reviewers(self):
        previous = self.fixture("pose")
        self.fixture("figure", previous)
        self.check("draw")
        self.fixture("pose", scope="changed")
        with self.assertRaises(Held):
            self.check("draw")
        self.job["silhouette"] = "  FIRST  "
        self.save_job()
        pose = self.fixture("pose")
        figure = self.fixture("figure", pose)
        self.fixture("drawing", figure)
        with self.assertRaisesRegex(Held, "separate reviewer"):
            self.check("dress")

    def test_no_implicit_consent_or_grade_override(self):
        for fields in (dict(veto=True), dict(uncertainties=["wrist"]), dict(approved=False),
                       dict(blocking=["elbow"]), dict(checks={}), dict(reviewer="author")):
            self.fixture("pose", **fields)
            with self.assertRaises(Held):
                self.check("construct")
        self.job["anatomy"] = self.job["author"]
        self.save_job()
        self.fixture("pose")
        with self.assertRaises(Held):
            self.check("construct")

    def test_unresolved_second_read_overrides_drawing_pass(self):
        pose = self.fixture("pose")
        figure = self.fixture("figure", pose)
        drawing = self.fixture("drawing", figure)
        with self.assertRaises(Held):
            self.check("dress")
        report = json.loads((self.folder / "drawing-review.json").read_text())
        report.update(reviewer="fourth", stage="silhouette", veto=True)
        report["checks"]["silhouette"] = report["checks"]["torso"]
        report["checks"]["balance"] = report["checks"]["support"]
        second = self.folder / "silhouette-review.json"
        second.write_text(json.dumps(report))
        with self.assertRaises(Held):
            self.check("dress")
        report["veto"] = False
        second.write_text(json.dumps(report))
        both = self.check("dress")
        self.assertNotEqual(both, drawing)
        self.job["construction_window"] = [480, 180, 1024, 1536]
        self.save_job()
        window = self.folder / "window.png"
        window.write_bytes(b"nested projection")
        for role in ("drawing", "silhouette"):
            with self.assertRaisesRegex(Held, "construction window"):
                self.check("dress")
            path = self.folder / f"{role}-review.json"
            report = json.loads(path.read_text())
            report.update(window=self.job["construction_window"], window_sha256=digest(window))
            path.write_text(json.dumps(report))
        both = self.check("dress")
        window.write_bytes(b"shift")
        with self.assertRaisesRegex(Held, "construction window"):
            self.check("dress")
        window.write_bytes(b"nested projection")
        self.fixture("design", both)
        with self.assertRaises(Held):
            self.check("study")
        comparison = json.loads((self.folder / "drawing-review.json").read_text())
        comparison.update(stage="alignment", previous=both, sha256=digest(self.folder / "model.png"))
        (self.folder / "alignment-review.json").write_text(json.dumps(comparison))
        self.check("study")
        comparison["uncertainties"] = ["Casting hand changed under glove"]
        (self.folder / "alignment-review.json").write_text(json.dumps(comparison))
        with self.assertRaises(Held):
            self.check("study")
        comparison["uncertainties"] = []
        (self.folder / "alignment-review.json").write_text(json.dumps(comparison))
        previous = self.check("study")
        self.fixture("paint", previous)
        for role, file in (("anatomy", "drawing"), ("identity", "design")):
            with self.assertRaises(Held):
                self.check("render")
            review = json.loads((self.folder / (file + "-review.json")).read_text())
            review.update(stage="study-"+role, previous=previous, sha256=digest(self.folder / "study.png"))
            self.job["study-"+role] = self.job[role]
            self.save_job()
            (self.folder / f"study-{role}-review.json").write_text(json.dumps(review))
            with self.assertRaisesRegex(Held, "fresh independent director"):
                self.check("render")
            review["reviewer"] = self.job["study-"+role] = "blind-"+role
            self.save_job()
            (self.folder / f"study-{role}-review.json").write_text(json.dumps(review))
        self.check("render")
        paint_path = self.folder / "paint-review.json"
        paint = json.loads(paint_path.read_text())
        archive = self.folder.parent / "other" / "held-study-01"
        archive.mkdir(parents=True)
        archived = archive / paint_path.name
        archived.write_text(json.dumps(dict(paint, reviewer="different")))
        with self.assertRaisesRegex(Held, "new submission"):
            self.check("render")
        archived.write_text(json.dumps(dict(paint, reviewer="  BLIND-identity ", sha256="old")))
        with self.assertRaisesRegex(Held, "prior paint panel"):
            self.check("render")
        archived.write_text(json.dumps(dict(paint, reviewer="different", sha256="old")))
        self.check("render")
        paint["checks"]["overall_match"]["score"] = 4
        paint_path.write_text(json.dumps(paint))
        with self.assertRaisesRegex(Held, "paint.overall_match"):
            self.check("render")
        del paint["checks"]["overall_match"]
        paint_path.write_text(json.dumps(paint))
        with self.assertRaisesRegex(Held, "paint.overall_match"):
            self.check("render")
        self.fixture("paint", previous)
        review["veto"] = True
        (self.folder / "study-identity-review.json").write_text(json.dumps(review))
        with self.assertRaises(Held):
            self.check("render")


if __name__ == "__main__":
    unittest.main()
