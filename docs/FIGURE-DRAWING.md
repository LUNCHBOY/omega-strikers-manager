# Figure drawing review for striker cards

## What went wrong on Warp Shot

The first review treated the edge of a white shoulder cap under the chin as proof of a shoulder. It placed an elbow at a sleeve chevron without showing a change of plane or an overlap there. The visible arm reads as a forearm starting at the neck. The lifted leg hides the hip that would explain its length. Giving a point a coordinate did nothing to resolve either ambiguity. Revising the back boot left the pose unchanged.

For the redraw, choose the camera and establish the support foot, pelvis, rib cage, two shoulder sockets and head in one rough drawing. Keep the aiming elbow below the chin with a visible space between jaw and sleeve. Give the rear arm a distinct bend and put the portal behind the joints. Show the leading hip turning into the landing thigh. Review that rough before adding shoulder roses, hair, fabric, light or portal effects.

## Why the later Step C landing is also withdrawn

The later Step C pencil and paint also failed. The [withdrawal record](WITHDRAWN-ART.json) supersedes permission to color that pencil. Reducing the projected boot and drawing the shin shorter cannot, on their own, establish depth. The same two changes can occur in a distorted drawing. A reviewer needs evidence for the turn at the hip, the orientation of the knee, the bend behind it, the ankle and the sole as a connected action. Test the direction of each leg independently with the effects and the opposite limb covered. Then put the two legs together and check the pelvis, direction of travel and contact with the floor.

For a bent knee, [Prokopenko's leg construction lesson](https://www.proko.com/course-lesson/how-to-draw-legs-bone-anatomy-for-artists/) distinguishes the bony landmarks around the hinge. The center of an armor plate can be offset from the joint. Measure the segment from the inferred hinge and identify which visible contours support that inference. If the only way to find the hinge is to accept the illustrator's proposed coordinates, the pose needs to change.

## What survives on the card

The rejected 1024 × 1536 color study has a second problem. The portal rim frames the trailing boot, but both the boot and the receiving knee disappear behind the rules. On the forge card even the open hand loses its fingertips. The player would see a caster beside a glowing arc. A warp needs evidence of an actual crossing high enough to survive the interface.

The table documents the **former** rules shade at the time of the rejection. It shows calculated percentages of the source color contribution rounded to the nearest percent. It assumes a full-source portrait frame, full opacity and no badge or text at the sampled point. These are predictions for a rejected drawing, without a runtime installation. They do not measure anatomy or replace screenshots.

| Client face in design pixels | Eyes (530,350) | Trailing thumb (933,770) | Little finger (882,890) | Lead knee (211,1040) | Rear shoe (791,1190) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Reward 340 × 490 | 100 | 29 | 2 | 0 | 0 |
| Forge upgrade 192 × 282 | 100 | 12 | 0 | 0 | 0 |
| Starter 192 × 295 | 100 | 16 | 1 | 0 | 0 |
| Deck 224 × 360 | 100 | 54 | 12 | 0 | 0 |
| Full deck 224 × 298 | 100 | 17 | 0 | 0 | 0 |

To reproduce the historical calculation, use the portrait branch of `PlayArt::face_uv` in `roguelite_ui/plays.rs`. Set the visible height to the smaller of 1536 and 1024 divided by face aspect. Center the visible width horizontally and align the top at zero. Convert each point to that rectangle's UV. Use the corresponding `title_y` in `ccg_card.rs` and square `1 - dim` from the legacy branch in `assets/shaders/persona_ui.wgsl`.

The revised portrait shader retains color beneath the rules, with a stronger reduction for bright surfaces. Labels still hide parts of the gesture. Test the release client at both resolutions and check that the action remains distinct from the other moves in the same kit.

For the next composition, let the near edge of the opening pass **in front of** a receding cape panel and **behind** the advancing shoulder, visibly connecting the upper and lower parts of the crossing. Leave the firing fingers clear of the cost badge. Test the whole pose first, including the part the interface covers. Then cover the lower portion and ask a reviewer to identify the move without seeing its title. If they see only a standard cast, revise the composition.

## Inspection order and sources

1. **Read the movement without labels.** Identify the beat just before contact, at contact or on recovery. Identify the push, counterbalancing mass and intended line of travel. A still guard can brace between two feet. A dash can have its weight outside a planted foot, but the next step must make sense. Compare the opposing masses in [Eridey's action drawing examples](https://www.clipstudio.net/how-to-draw/archives/156164).
2. **Place the torso first.** Decide which side of each shoulder and hip pair is nearer. Use the chest centerline, base of neck and pelvic landmarks to draw the turn between the two volumes. Carry each clavicle out to the shoulder over the rib cage. Check that the head can turn from the visible neck base without meeting a raised arm. See [shoulder construction](https://www.proko.com/course-lesson/anatomy-of-the-shoulder-bones) and [surface landmarks](https://www.proko.com/course-lesson/landmarks-of-the-human-body/).
3. **Draw through the arms.** Follow each upper arm to the hinge. At a bend, distinguish the point of the elbow from the inner fold. Follow the little-finger side to the wrist. A palm turn involves rotation through the forearm. Use the plane of the wrist to predict where the thumb, knuckles and grip belong before looking at the hand. Check against [arm bones and rotation](https://www.proko.com/course-lesson/how-to-draw-arm-bones-anatomy-for-artists/) and [Miyuli's hand and foot drawings](https://www.clipstudio.net/how-to-draw/archives/156318). A sleeve stripe alone gives no hinge location.
4. **Follow the legs both ways.** Trace from the floor through sole, ankle, shin and knee to the hip socket. Then reverse it. Distinguish the kneecap from the hinge and check which way the toes and heel turn. Check contact shadows against the planted foot. Compare lengths with the individual standing model using [leg construction](https://www.proko.com/course-lesson/how-to-draw-legs-bone-anatomy-for-artists/). Adult ratios cannot determine a child's proportions.
5. **Test the depth claim.** If one segment appears unusually short, identify what goes toward or away from the viewer. Check the implied size change, overlap order and continuation at both ends. Try an alternate camera on a matching pose using [Clip Studio's approach to pose references](https://www.clipstudio.net/en/characterart/pose-reference/). A possible reconstruction cannot rescue an unreadable drawing. The viewer only gets the finished camera. Compare the direction and scale of the foreground action with the [manga composition demonstrations](https://www.clipstudio.net/oekaki/archives/152740).
6. **Check the actual design and finish.** Use the supplied originals for silhouette, age, gear, expression and line weight. [Jesse Li's initial lineup](https://liyart.artstation.com/projects/4X44PW) and [later characters](https://liyart.artstation.com/projects/Za04Km) credit JimboBox for the goal compositions and Li for the final rendering. Compare the pose separately from the rendering. A recognizable face cannot establish sound limb construction.
7. **Check the image in play.** Inspect the original, the reward and the forge at 1280×720 and 1600×900. Check both hands, elbows, weapon contacts and the gesture defining the move. Look again with the name covered. Confirm the client actually rendered the material. A missing shader or unverified crop invalidates that capture.

## Independent decision

Give the independent reviewer the source files, poses, card effects, acting notes and actual captures. Withhold proposed scores, joint coordinates and the artist's explanation until the reviewer has made a first reading. If the reviewer has to invent a concealed joint to explain the silhouette, record what is missing and hold the pose. Ordinary occlusion is acceptable when surrounding forms establish a coherent movement. State what remains hidden.

Score anatomy, movement and balance, perspective, design identity, anime finish, acting, readability and execution separately. Record the lowest specific issue, its location and the change needed to remove it. A 9 requires a clear action, defensible construction and no material defect in that category. An 8 or less blocks progression. A confirmed anatomical defect also blocks progression at any score. Never average the scores. Verify the new image and its actual crops independently after a correction.
