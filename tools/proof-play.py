"""Render a single pending or approved card illustration without installing it."""
import argparse
import json
import shutil
import subprocess
import tempfile
from pathlib import Path

from PIL import Image
from art_stages import require

root = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("card", help="Built-in card ID")
parser.add_argument("art", type=Path, help="A single illustration, including any construction bleed")
parser.add_argument("--starter", action="store_true", help="Also select this move in the opening draft (week-one moves only)")
parser.add_argument("--frame", type=int, nargs=4, metavar=("LEFT", "TOP", "RIGHT", "BOTTOM"),
                    help="Portrait frame within the master. Defaults to the entire image")
args = parser.parse_args()
cards = json.loads((root / "assets/data/cards.json").read_text(encoding="utf-8-sig"))
card = next((c for c in cards if c["id"] == args.card), None)
if card is None:
    parser.error("Expected a card ID from assets/data/cards.json")
try:
    require(args.card, "render")
except (OSError, AttributeError, KeyError, TypeError, ValueError) as exc:
    parser.error(f"Pre-render review incomplete. {exc}")
owner = card.get("striker_hint")
if args.starter and not owner:
    parser.error("Only striker moves appear in the opening draft")
with Image.open(args.art) as image:
    w, h = image.size
    frame = args.frame or [0, 0, w, h]
    l, t, r, b = frame
    if image.format != "PNG" or image.is_animated:
        parser.error("Use a single PNG")
    width, height = r - l, b - t
    if not (0 <= l < r <= w and 0 <= t < b <= h and
            (width == 2 * height or 3 * height <= 5 * width <= 4 * height)):
        parser.error("Expected portrait art (3:5 through 4:5) or a legacy 2:1 frame")
    image.verify()

target = root / "target"
client = target / "release/os_client.exe"
if not client.exists():
    parser.error("Build the release client first")
with tempfile.TemporaryDirectory(dir=target, prefix="play-proof-") as temp:
    stage = Path(temp)
    shutil.copyfile(client, stage / client.name)
    shutil.copytree(root / "assets", stage / "assets")
    plays = stage / "assets/ui/plays"
    frames = json.loads((plays / "frames.json").read_text())
    waiting = json.loads((plays / "pending.json").read_text())
    name = (owner or "common").lower() + "_proof_actions.png"
    shutil.copyfile(args.art, plays / name)
    frames[args.card] = [name, *frame]
    if args.card in waiting:
        waiting.remove(args.card)
    (plays / "frames.json").write_text(json.dumps(frames))
    (plays / "pending.json").write_text(json.dumps(waiting))
    # Use one invocation so all views share the same before/after inventory check.
    views = ["reward", "forge", "deck"]
    if args.starter:
        views.append("starter")
    screens = ",".join(f"proof_{view}_{args.card}" for view in views)
    subprocess.run([shutil.which("pwsh") or "powershell.exe", "-NoProfile",
                    "-File", str(root / "tools/review.ps1"),
                    "-Capture", "-GameDir", temp, "-Evidence", str(target / "proofs"),
                    "-Screen", screens], check=True)
