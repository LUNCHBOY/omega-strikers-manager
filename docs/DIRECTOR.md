# Club Manager direction and acceptance

Each reviewer must give every required check at least 9 out of 10, including final card execution, style, anatomy and design fidelity. Judge every deliverable separately. A strong title cannot cancel out a weak card, an inaccurate character or a broken save.

## One active card, in order

Only the assigned reviewing directors give scores and sign approvals. The coordinator maintains the assignment, routes findings and verifies the records. The artist can flag a defect for correction. Neither can supply or override a director's judgment. The lead who examines the final card in the client must be a separate reviewing director.

Judge every submission as the first. Previous reviews have been too lenient. Supply only the current image, framing, move, original references, approved construction where relevant, and required client views. Give revised paintings to fresh reviewers without the history. No past scores, correction list, artist rationale or iteration number. Review the whole submission against the full standard every time. Improvement, effort and elapsed time earn no credit. A new issue anywhere in the image can stop progress. Document concrete differences and unresolved details. No average can cancel a veto. Only after all judgments are in may the coordinator compare findings to check for regressions and brief the artist.

Use separate review folders. The [Warp Shot inspection script](../art-review/Estelle/EstelleWarpShot/release-02/inspect.ps1) supplies each director with identical source bytes and a comparison board. Keep the reports apart until all directors have submitted. Check each source hash and reviewer identity before collecting the reports. Preserve all three reports and the source in the card folder after a veto. The render check rejects previously reviewed paint sources and repeat paint panel members across the card's construction folders. The final examiner must also give every category at least 9/10, including perspective, movement, acting and legibility.

[The current assignment](../art-review/current-card.json) selects one card and one new construction. No parallel illustration jobs. The director calls the next artist only after checking the preceding decision. Prior images, generations, poses and screenshots are excluded. Original supplied design assets and real movement references remain available. Keep all studies outside the client. Show no unfinished artwork in chat.

| Hand off to | Evidence that must already exist |
| --- | --- |
| Unrendered construction | A separate anatomy director has accepted the written pose and physical reference. |
| Private construction drawing | The same anatomy director has inspected and approved the actual unrendered construction, including body volumes, finger chains, weight, camera projection and foot contacts. |
| Character construction | The anatomy director has visually reviewed the resulting unpainted drawing with the original figure. Reject drift even when the underlying plan passes. |
| Line and color study | The character director has approved the character proportions, costume, equipment and acting on the model drawing. |
| Finished rendering | The style director has compared the study with the originals at matched face and material scale. Anatomy and character directors have both checked the same study for changes introduced by the paint. |
| Client installation | All three independent final reviews and the lead's in-game review pass for this exact final image and frame. |

Run `python tools/art_stages.py EstelleWarpShot construct` for the first handoff. Use `draw`, `dress`, `study` and `render` for the subsequent checks. Record separate decisions using the inputs and fields in [the stage checker](../tools/art_stages.py). Each decision after the first carries the preceding verdict's SHA-256 in `previous`. Do not reuse any later decision after a change. A pending or negative decision stops work at that stage. Numeric checks verify records only. No sketch, paint or image generation begins from the written pose alone.

Every assignment names the artist and a second reviewer who reads the bare silhouette without the construction data. Both `drawing-review.json` and `silhouette-review.json` must cover the identical contour drawing. When clothing is added the anatomy director checks the dressed figure against the approved drawing. The character director reviews the same model separately. Both `alignment-review.json` and `design-review.json` must agree before any color work. Use the combined stamp from the command after each set of decisions.

When the job specifies a construction window, the figure director and silhouette director each inspect both the complete drawing and the intended framing. Both record the wide drawing hash in `sha256`, the nested view hash in `window_sha256` and its left, top, width and height in `window`. The model artist uses the nested view for this card. Later paint reviews require new independent directors assigned as `study-anatomy`, `study-identity` and `style`.

Keep prior source and verdict pairs together when changing a submission. At final signoff copy the actual job descriptor into the card's `production` field in ART-REVIEWS.json and the stamp returned by the render check into `render_authorization`. Packaging rechecks the whole chain independently of the active assignment.

## Art direction

Use the supplied ensemble in [the title source](../assets/ui/season/ensemble.png) for proportions, silhouette, clothing, shape hierarchy and facial expression. Match an individual to their own model and the six existing assets at game scale. Check the source before drawing and compare side by side after rendering. A face, weapon or limb hidden by another character in the source is unverified. Never treat an earlier generated approximation as the source of truth.

- [Jesse Li's lineup](https://liyart.artstation.com/projects/4X44PW) establishes gesture, cast scale and character features.
- [Jason Lavoie's environment work](https://jasonlavoie.net/projects/2q236a?album_id=25211) and the [lobby](https://steamcommunity.com/sharedfiles/filedetails/?id=2863934392) establish the space around the athletes. Use confident shape grouping, atmospheric depth, restrained highlights and a clean play surface.
- [The in-game draft](https://www.148apps.com/omega-strikers/omega-strikers-advanced-tips/) guides the size and clarity of a reward. A signature card needs an illustration and an identifiable move. Verify that the picture reads at the smallest card size. The symbol is secondary to the illustration.
- Read [the roster](https://omegastrikers.wiki.gg/wiki/Strikers) and inspect each model. Examples include [Asher](https://www.artstation.com/artwork/X1Lx2D), [Ai.Mi](https://striker.artstation.com/projects/YKYXWd), [Rune](https://maddytaylor.artstation.com/projects/WBQAlD), [Zentaro](https://maddytaylor.artstation.com/projects/9EknyO) and [Rasmus](https://striker.artstation.com/projects/XJ3klD).

The prototype establishes combat and the six accepted player designs. Its menu panels and backgrounds are excluded from the design brief. Preserve approved small icons. A new illustration must respect the focal point, anatomy, visual density and color relationships of its reference. Do not manufacture extra lighting effects or replace scenes with generic geometric scenery.

## Line and color reference

The style director records the overall resemblance to the supplied game paintings first, before examining individual features. Compare the full composition at normal viewing distance and describe the largest shapes of light and shadow, degree of blending, and relative attention given to the face, action and clothing. The `overall_match` decision stands on its own. Separate marks for edges, values, palette and brushwork cannot offset a mismatch.

Use the [original roster and goal illustrations](https://liyart.artstation.com/projects/4X44PW) to judge finish. The character designer credits JimboBox for the composition and initial drawing of the scoring images. The [Asher model breakdown](https://www.artstation.com/artwork/X1Lx2D) is useful for construction. Equipment placement comes from the character sheet. The goal illustration determines edge weight and face proportions.

Compare the faces at the same size. On [Juliette](../assets/ui/plays/juliette_goal.jpg), the upper lashes have more visual weight than the lower jaw, ribbon, drawstring or outer hair contour. Retain sparse fine lines on the shadow side of overlaps. Separate most interior planes by local color. Keep her muted red-brown hair mass, one vivid red forelock, warm complexion, nose highlight and clear amber eyes. On [Estelle](../assets/ui/plays/estelle_goal.jpg), the lighter hair locks turn using neighboring blues. The dark collar sweeps up the cheek. Keep that shape distinct from her mole and pearl. Light cloth uses cool shadows. Avoid uniform black keylines, heavy ink around light fabric, high-contrast bevels, coarse texture and continuous luminous rims.

Inspect a full-size proof beside the goal art, then a compact example beside its full-size version. Check color, line width, eyelashes, internal edges and equipment before accepting the drawing. A corrected pose can still fail the line and color check.

## Three independent card reviews

The artist delivers one illustration at a time. A director assigns three separate reviewers who had no part in drawing it. Each receives the same source PNG, proposed frame, original design references, move and biography, and native client captures. Withhold the artist's explanation, previous grades and other verdicts until all three submit. A reviewer who cannot resolve a feature records the uncertainty and holds the piece. The lead checks the artwork and card layouts separately and cannot override a veto.

| Reviewer | Inspect independently | Example that blocks approval |
| --- | --- | --- |
| Anatomy and motion | Start at the floor, follow weight through the torso, then trace every limb through clothing and gear. Check the camera and finger orientation. Use the [numbered Lezhin sample studies](INDEPENDENT-VISUAL-EXAMINATION.md) and actual joint references. | A shin reads as reversed or an elbow requires a joint the drawing cannot support. |
| Character and acting | Compare age, proportions, side, scale, seams, fasteners and expression to the supplied concept, goal, ensemble and biography. Identify the move from the action. | Correct colors conceal a short weapon or a plate on the wrong side of a hand. |
| Splash illustration | Match the distance between the eyes for the face comparison. Separately match the widths of equivalent pieces of equipment. Compare strongest and weakest lines, disappearing edges, the shapes of lit planes and the direction of individual brush marks. | Every pale plane has the same closed border, matching bright bevel or perfectly blended shadow. A generic texture overlay also fails. |

The lead reads the **actual** reward, forge, deck and eligible starter cards at both resolutions. Verify title, rules, cost, silhouette and decisive contact. Cover names and compare adjacent actions. A beautiful source that loses the action in the client stays out. Preserve both the passing and failing observations. All three reviewers repeat their checks after a repaint or crop change. Do not carry forward a grade from another card.

For final review run `python tools/build-playbook.py --candidate CARD_ID FILE.png` with the same optional `--frame LEFT TOP RIGHT BOTTOM` as the proof renderer. It returns the subject, revision, image hash and frame without installing the drawing. Give each reviewer only this metadata and the evidence. They submit separate `anatomy.json`, `identity.json` and `style.json` records under `art-review/panels/<subject>/<revision>/`. Use separate working folders until all verdicts are in. Include the four returned fields, the file stem as `role`, actual `reviewer`, `approved`, `veto`, lists of `blocking` issues and `uncertainties`, and `checks` keyed by the five names in [the validator](../tools/figure_review.py). Each check includes `reference`, `observed` and `score`. For a common card without a character use the object checks. Enter the artist's identity in `artist` alongside the two final records in ART-REVIEWS.json. The independent summary may come from one of the specialists. The artist and lead cannot take a specialist seat.

Before installation repeat the candidate command with `--check-panel ARTIST DIRECTOR` using the actual two names. For a common card without a figure add `--no-figure`. Every final check requires at least 9/10, explicit approval, a false veto and two empty issue lists. Earlier vetoes stay in force. Both preview and release packaging check every installed illustration. The software checks records and revision identity. People or reviewing agents still have to look at the art. An incorrect approval must be withdrawn, recorded in WITHDRAWN-ART.json, removed from both game and preview, and returned to pending.

## Card source and review

Before continuing any drawing, have an independent art director assess the original figure and its card crops without the artist's reasoning, previous scores or suggested joint positions. Use the [figure drawing research and inspection procedure](FIGURE-DRAWING.md). Every category needs at least 9/10. Any unresolved anatomical ambiguity or defect vetoes the drawing regardless of the numbers. A failed drawing goes back to construction. A changed image or crop needs a fresh decision. Final release retains the separate illustration standards above.

Each decision in [FIGURE-DECISIONS.json](FIGURE-DECISIONS.json) refers to the exact source hash and crop. Record the evidence for each decision in [the independent audit](INDEPENDENT-FIGURE-AUDIT.md). Keep the original findings for held work. The playbook check rejects a missing, stale, self-reviewed, incomplete or vetoed decision. It verifies the record only. Judging the drawing requires the independent visual review.

Check [withdrawn drawings](WITHDRAWN-ART.json) before using any earlier decision. The Step C Warp Shot construction verdict was withdrawn after a missed leg distortion. Its reviewer is retired from judging. The new examiner works from the original design and the current drawing without previous opinions or grades. Keep construction studies private. Require separate evidence for the drawing, its rendering and the card composition. A single category below nine or a material anatomical ambiguity stops progression. Record what is visible, what remains uncertain and what must change.

Read the [acting notes and linked biographies](ACTING.md) before posing a striker. State what the player is reacting to. The reviewer must check the face, gaze and gesture for that moment. A mismatch blocks acceptance even with correct equipment and proportions.

Start each move as a new illustration. Use the supplied model, goal art and portrait for reference only. A screenshot, cutout, mirrored pose or reframed section of those files fails the illustration requirement. Use the original goal painting for line weight, brushwork, color and face construction. Never use a discarded version as a style or pose input.

Review each move separately. Trace both arms from the shoulders through the elbows and wrists. Check left and right, palm versus back, thumbs, visible fingers, hardware, feet, hair, facial marks, age and clothing. Check the entire weapon from its grip to the impact point. A detail concealed in a pose stays unverified. Compare each revision to the originals. Require at least 9/10 character fidelity. Record unresolved findings even when only one panel in a sheet fails.

Compare each new card at forge size against the other moves in the same kit with the labels covered. Check what changed in the action itself. For example, make a warp read from the step through the opening and a dash from the push off the ground. Reversing a stationary cast or changing the beam color alone fails that comparison.

### Anatomy comes first

Before detailing a costume, inspect the whole action as if the weapon, equipment and effects were absent. Show the support foot or point of takeoff, knee direction, hip line, ribcage, shoulder line and gaze. Start at the ground and trace how force reaches the active hand. Check what the other arm does to balance that movement. Verify which side of each elbow folds and the relationship of the palm and thumb to the forearm. An upper arm, forearm and fist can each look correct separately while the whole movement is impossible. A glove, cloak or sleeve cannot explain a missing joint.

For the sword draw, use the [standing measurements](ART-REVIEW.md) and compare blade, handle, hand and sheath separately. Check the blade clears the mask, horns, hair and legs throughout the gesture. Sight along the tang from pommel through the fist and guard into the base of the blade. The wrist continues the forearm. The hilt sits across the palm. Check clearance past the lead knee and the retreat of the scabbard past the far hip. For the punch, follow the turn of the hips and sternum into the leading shoulder. For a cast, identify the weight shift that directs the spell and trace the relaxed elbow on the other side. A pose must work before a reviewer sees the equipment checklist. If a joint reads as broken in silhouette, redraw it even if every joint center can be labelled.

An anatomical defect vetoes an individual illustration at every score. If the anatomy cannot be established from the drawing, hold the piece for a wider construction view of that pose. Never use approval of the face, finish or costume to pass the underlying figure. A teammate must independently check the same revision. A sprite under correction is ineligible as a reference.

1. Start from the final character sheet. Mark the chin, eyes, shoulder joints, elbows, wrists and grip in the same view. Use head size to compare scale and account for foreshortening. Explain the projected lengths with the pose. Reject a limb that changes length to fit the crop.
2. For Juliette, check the [outer housing](../assets/ui/plays/juliette_concept.jpg) and the [angled padding and sleeve](../assets/ui/plays/juliette_goal.jpg). The [running ensemble](references/running.png) shows her right hand grasping a transverse handle. The sleeve sits inside a rigid housing against a solid dark red lining and two transverse straps keep the arm in place. The rounded bumper projects beyond her knuckles. The two silver plates each carry one triangle pointing at the bumper. The long rails follow the forearm down to the elbow. The inner grip hides behind those rails in the outside view. Her left hand wears the small glove with tabs on the back alone.
3. Verify that the joints still read after framing. Review at native resolution and at the actual size used in the client. An ambiguous joint at either size blocks signoff. List the evidence and disposition for each changed move.

Design each new move as a full-bleed portrait, preferably 2:3. Paint through all four edges. Place eyes, hands, signature gear and the decisive contact in the upper middle. Leave room for cost in the top left and stacks at right. The lower portion continues behind the title and rules, ending with the action. Inspect the face across the reward, forge, starter and deck sizes. Use the source browser to inspect artwork and the rendered client to judge composition.

The client reads only action illustrations ending in `_actions.png`. Record integer frame edges in `assets/ui/plays/frames.json`. Portraits from 3:5 to 4:5 are supported. Existing 2:1 proofs have separate portrait framing in the client. Run `python tools/build-playbook.py` with Pillow to verify the file inventory and regenerate the offline comparison view. Select a move and use the arrow keys to compare adjacent illustrations with the model. Updating `docs/ART-SOURCES.json` records file identity only. It grants no visual approval.

During production, every undrawn move is explicitly listed in `assets/ui/plays/pending.json`. This keeps a missing illustration distinct from accidental data loss. Use the existing icon in the development client. Keep proofs outside the runtime asset folder. Remove a move from pending only after its actual illustration has cleared the visual checks.

For a striker illustration, run `python tools/proof-play.py JulietteFirePunch path/to/proof.png` with the actual card ID and the new portrait PNG. The tool copies the release client and assets into a temporary directory, inserts just that proof and captures both reward and forge views at both resolutions under `target/proofs`. These are staging captures. They cannot replace the final build review. Inspect finger counts and attachment points at full size even if an error disappears in the smallest crop.

For each move, `python tools/build-playbook.py --revisions` identifies the current frame, source, references and acting direction by digest. Record this as `revision` in that card's entry in `docs/ART-REVIEWS.json`. The `director` and `independent` records each require distinct reviewer names in `name`, observations in `anatomy`, `equipment`, `acting`, `finish` and `card_size`, a `blocking` list and an explicit `approved` decision. Any open note, missing review, pending play or changed source blocks `python tools/build-playbook.py --check-release`. Code checks the evidence and cannot evaluate anatomy.

Both reviewers separately record `scores.execution` and `scores.style` for each illustration. Striker cards require `scores.anatomy`, `scores.character_fidelity`, and explicit observations in `balance` and `movement`. For a common card depicting a figure, apply the same figure checks. A score below 9, a missing score or any unresolved objection blocks approval. An artist cannot approve their own work alone. Unassigned illustration files also fail the inventory check. Keep working drawings in a separate directory.

## Review loop

1. The director defines the next decision, its owner, reference and failure cases. Establish one representative screen or asset first. Keep every rejected batch out of the playable build.
2. The implementer renders the actual game with representative data. Include long names, full decks, unavailable purchases, losing results and a live saved decision. An asset sheet or a design mockup alone is insufficient.
3. A reviewer who did not implement the work independently inspects the result at 1280×720 and 1600×900. They record evidence, two scores, a defect location and a concrete change if either score falls below nine.
4. The director inspects the evidence independently, reconciles disagreements using the actual reference and records both assessments. The lower assessment prevails. A critical error blocks release whatever the numeric score.
5. Fix the identified cause, rerender, and repeat the review on the new build. A changed executable, asset or screenshot invalidates signoff. No blanket approvals, inferred scores or passes based on elapsed time.

## Scoring

Give each category 0, 1 or 2. Zero means missing or wrong, one means a visible compromise, two means demonstrated at both sizes. Keep the evidence for each score.

| Execution | Style match |
| --- | --- |
| Primary action or gameplay state is immediately clear | Silhouette and recognizable features match |
| Text, cost, target and effect can be read without zooming | Anatomy, perspective and equipment construction are sound |
| Controls and interaction feedback work in all showcased states | Color grouping and light direction match the reference |
| Layout stays intact through resize and long content | Illustration and environment have appropriate detail at native scale |
| No defective transitions, asset errors or data loss | Typography, framing and illustration have a consistent sports identity |

Incorrect anatomy, an incorrect character, a missing asset, a hidden option, a cropped price, a soft lock, an overwritten save or unreadable gameplay blocks acceptance. A reviewer cannot waive a blocker by assigning an average.

## Gameplay evidence

Verify the first draft, every build path, roster swaps, the shop, pending decisions, in-match saves, backup recovery, the playoff cutoff, all three rounds and a fresh season. Exercise all venues, both field directions and every roster slot. Separate functional pass counts from win-rate analysis. A seeded winning tour alone cannot establish balance.

## Packaging

`tools/review.ps1 -Capture` records the built Windows game in an isolated folder. `tools/review.ps1 -Check` checks the evidence against the current build. An empty review is pending. The review is deliberately human-scored. Code verifies provenance, completeness, blockers and arithmetic only.

A local preview is for review and may have open findings. Only an accepted release can be distributed as a final build. Verify the supplied external animation sheets in the game before release. Do not generate or modify animation files in this task.

