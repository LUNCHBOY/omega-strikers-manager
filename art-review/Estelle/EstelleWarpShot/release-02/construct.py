"""Estelle's foreground cast. Numeric construction only, no image output.

Units are proportional to the supplied front model's pixels. The drawing is
stylized. Lengths here are design measurements, not human body norms.
"""
from pathlib import Path
from math import sin, cos, radians, degrees, acos, sqrt
import json
import sys
import numpy as np

out = Path(__file__).resolve().parent
root = out.parents[3]
sys.path.insert(0, str(root / "tools"))
from art_stages import require, digest

card = "EstelleWarpShot"
active, previous = require(card, "construct")
assert active == out
points, bodies, axes, checks = {}, {}, {}, {}
v = lambda *x: np.array(x, dtype=float)
X, Y, Z = np.eye(3)
length = np.linalg.norm


def unit(u):
    return u / length(u)


def direction(a):
    return cos(radians(a))*X + sin(radians(a))*Z


def point(name, p):
    points[name] = p
    return p


def span(name, a, b, radii, guide=Z):
    # Variable elliptical sections along the shaft. Each row is a fractional
    # position along the axis, then two radii. All measurements in model space.
    along = unit(b-a)
    width = unit(np.cross(along, guide))
    depth = np.cross(width, along)
    bodies[name] = dict(start=a, end=b, width=width, depth=depth, sections=radii)


def flex(a, b, c):
    return degrees(acos(np.clip(unit(b-a) @ unit(c-b), -1, 1)))


def chain(a, b, l1, l2, toward):
    axis = unit(b-a)
    d = length(b-a)
    x = (l1*l1 - l2*l2 + d*d)/(2*d)
    return a + x*axis + sqrt(l1*l1-x*x)*unit(toward - (toward@axis)*axis)


# A small transfer onto the casting leg with the pelvis still between the feet.
pelvis = point("pelvis", v(70, 956, -29))
chest = point("rib_cage", v(57, 1241, 9))
neck = point("neck_base", v(44, 1385, 10))
point("sternum", chest + 100*direction(105))
point("navel", v(50, 1067, 61))
axes["pelvis_left"] = unit(direction(12)-0.084*Y)
axes["chest_left"] = direction(15)
axes["face_normal"] = direction(37)
axes["gaze"] = direction(24)
span("pelvic_bowl", pelvis-87*Y, pelvis+105*Y,
     [(0,81,66),(.42,169,104),(.75,148,98),(1,117,80)], direction(102))
span("trunk", pelvis+35*Y, neck,
     [(0,146,92),(.21,100,82),(.49,122,100),(.73,151,112),(.92,151,81),(1,64,51)], direction(105))
span("neck", neck-40*Y, neck+119*Y, [(0,62,55),(.5,43,42),(1,54,55)])
face = axes["face_normal"]
skull = point("skull", v(47, 1551, 21))
chin = point("chin", skull-104*Y+73*face)
point("hair_crown", skull+145*Y)
point("nose", skull-47*Y+108*face)
point("nape", skull-53*Y-(59+26*22/28)*face)
# Horizontal cross sections independent of the sloping chin-to-crown chord.
# Radii are at the actual eye and ear planes. The nose is its own bridge.
head = [(-104,62,12,11),(-93,34,39,47),(-75,14,67,73),
        (-47,4,84,89),(-19,0,90,88/sqrt(1-(39/90)**2)),
        (-14,0,90/sqrt(1-(7/98)**2),98),(10,-3,93,100),
        (58,-8,83,89),(91,-9,58,64),(112,-9,8,10)]
span("head",skull-104*Y,skull+112*Y,
     [((y+104)/216,w,d) for y,z,w,d in head],face)
bodies["head"]["ring_centers"] = [skull+y*Y+z*face for y,z,w,d in head]
span("nose_bridge",skull-56*Y+90*face,skull-12*Y+90*face,
     [(0,6,2),(9/44,9,18),(.60,7,12),(1,6,8)],face)
for side, sign in [("L", 1), ("R", -1)]:
    point(side+"_eye", skull-19*Y+88*face+sign*39*direction(-53))
    point(side+"_ear", skull-14*Y-7*face+sign*90*direction(-53))

for side, sign in [("L", 1), ("R", -1)]:
    def pt(k, p):
        return point(side+"_"+k, p)
    def body(k, *args):
        return span(side+"_"+k, *args)
    lead = sign == 1
    hip = pt("hip", pelvis + sign*90*axes["pelvis_left"])
    ankle = pt("ankle", v((217 if lead else -284), 127, (-8 if lead else -39)))
    foot = direction(77 if lead else 114)
    transverse = np.cross(Y, foot)
    knee = pt("knee", chain(hip, ankle, 427, 477, foot))
    kneeface = unit(foot - unit(ankle-hip)*(foot @ unit(ankle-hip)))
    pt("patella", knee+60*kneeface)
    pt("crease", knee-45*kneeface)
    pt("lateral_ankle", ankle+sign*36*transverse-7*Y)
    pt("medial_ankle", ankle-sign*33*transverse+8*Y)
    heel = pt("heel_contact", ankle-127*Y-33*foot)
    ball = pt("ball_contact", ankle-127*Y+134*foot)
    pt("toe_tip", ball+71*foot+8*Y)
    pt("instep", ankle+74*foot-41*Y)
    pt("heel_block", heel+63*Y)
    for key, center, width in (("heel",heel,30), ("ball",ball,44)):
        pt(key+"_inside",center-sign*width*transverse)
        pt(key+"_outside",center+sign*width*transverse)
    body("thigh",hip,knee,[(0,92,98),(.28,99,106),(.64,81,77),(1,60,58)],foot)
    body("shin",knee,ankle,[(0,62,58),(.29,77,73),(.63,48,46),(1,38,40)],foot)
    body("boot",heel+71*Y,ball+71*foot+8*Y,
         [(0,36,64),(.18,45,59),(.55,48,36),(.78,45,19),(1,5,5)], Y)
    body("sole",heel+8*Y,ball+71*foot+8*Y,
         [(0,30,8),(.13,35,8),(.42,34,5),(.63,43,8),(167/238,44,8),(.81,40,8),(1,5,5)],Y)
    bodies[side+"_sole"]["profile"] = "flat sole"
    body("ankle",ankle+15*Y,heel+44*Y,[(0,38,40),(.65,43,48),(1,35,37)],foot)
    shoulder = pt("shoulder", v(45,1350,10) + sign*151*direction(15) + sign*6*Y)
    pt("clavicle_in", neck-10*Y+direction(105)*42+sign*14*direction(15))
    cap = pt("acromion", shoulder+34*Y-sign*9*direction(15))
    body("deltoid",shoulder-64*Y,shoulder+52*Y,
         [(0,36,47),(.34,57,65),(.62,59,62),(.85,42,53),(1,14,22)],direction(105))
    body("shoulder_girdle",neck-16*Y+sign*12*direction(15),cap-27*Y,
         [(0,48,61),(.24,38,68),(.66,32,66),(1,38,57)],direction(105))
    pt("scapula_lower",shoulder-direction(105)*62-sign*direction(15)*(55 if lead else 84)-122*Y)
    upper = unit(direction(23)-.025*Y) if lead else unit(v(-.51,-1,.13))
    lower = unit(direction(31)+.181*Y) if lead else unit(v(-.56,-1,.52))
    elbow = pt("elbow", shoulder+266*upper)
    wrist = pt("wrist", elbow+239*lower)
    fold = unit(lower-(lower@upper)*upper)
    pt("elbow_fold",elbow+34*fold)
    pt("olecranon",elbow-35*fold)
    body("upper_arm",shoulder,elbow,[(0,55,55),(.26,59,56),(.73,46,46),(1,37,37)],fold)
    body("forearm",elbow,wrist,[(0,39,38),(.25,48,45),(.67,34,32),(1,26,22)],fold)
    # A mirrored hand uses the opposite cross product. Thumb and pinky
    # roots remain ordered even when the palm rotates out of view.
    forward = unit(direction(28)+.213*Y) if lead else unit(v(-.41,-1,.33))
    palm = (-Y + 2.75*direction(115)) if lead else unit(v(1,.04,.27))
    palm = unit(palm-(palm@forward)*forward)
    radial = sign*np.cross(palm, forward)
    axes[side+"_palm"] = palm
    axes[side+"_radial"] = radial
    axes[side+"_fingers"] = forward
    pt("ulna", wrist-23*radial)
    pt("radius", wrist+25*radial)
    body("palm", wrist, wrist+89*forward,
         [(0,25,20),(.5,38,18),(73/89,39,15),(83/89,36,14),(86/89,22,11),(1,9,6)], palm)
    arcs = [(-1,1,2),(2,1,1),(28,88,49),(38,91,52)] if lead else [(7,10,5),(11,16,8),(14,21,9),(17,23,12)]
    for idx,(digit,advance,offset,lengths) in enumerate([
            ("index",83,28,[39,23,17]),("middle",85,9,[43,26,18]),
            ("ring",81,-10,[40,24,17]),("little",73,-28,[33,19,15])]):
        q = pt(digit+"_mcp", wrist+advance*forward+offset*radial+abs(offset)*.12*palm)
        angle = 0
        for key,dist,turn in zip(("pip","dip","tip"),lengths,arcs[idx]):
            angle += radians(turn)
            axis = unit(cos(angle)*forward + sin(angle)*palm + (.018*(1.5-idx))*radial)
            p = pt(digit+"_"+key,q+dist*axis)
            body(digit+"_"+key,q,p,[(0,8,8),(1,7,7)],radial)
            q = p
    q = pt("thumb_cmc",wrist+23*forward+24*radial+10*palm)
    directions = [(32,19,8),(30,-11,10),(18,-13,6)] if lead else [(32,22,14),(28,8,7),(21,2,5)]
    for k,dist,(f,r,n) in zip(("mcp","ip","tip"),(41,31,22),directions):
        p = pt("thumb_"+k,q+dist*unit(f*forward+r*radial+n*palm))
        body("thumb_"+k,q,p,[(0,11,10),(1,9,9)],radial)
        q = p
    # Each knuckle center has to be inside the hand, including the MCP
    # furthest from the wrist. Check the interpolated section at that depth.
    sections = np.array(bodies[side+"_palm"]["sections"])
    roots = {}
    for key in ("index_mcp","middle_mcp","ring_mcp","little_mcp","thumb_cmc"):
        u = points[side+"_"+key]-wrist
        t = u@forward/89
        assert 0 < t < 1
        w,h = (np.interp(t, sections[:,0], sections[:,i]) for i in (1,2))
        roots[key] = np.hypot((u@radial)/w,(u@palm)/h)
        assert roots[key] < 1, (side,key)
    checks[side+"_knuckle_relative_radii"] = roots
    checks[side] = dict(knee_flex=flex(hip,knee,ankle),elbow_flex=flex(shoulder,elbow,wrist),
                        wrist_turn=flex(elbow,wrist,wrist+forward),
                        palm_rotation_from_fold=degrees(acos(fold@palm)),
                        toe_out_from_court_forward=degrees(np.arctan2(foot[0],foot[2])))

point("release",points["L_middle_tip"]+72*axes["L_fingers"])
# Vertical film back. Shift the nested viewfinder down from eye level, without pitching the lens.
across, depth = direction(-44), direction(46)
target = 134*across + 1375*Y
distance = 2450
width = 740
origin = v(512,490)
def project(p):
    delta = p-target
    return origin+v(across@delta,-Y@delta)*1024/width*distance/(distance-delta@depth)
camera = dict(center=target,position=target+distance*depth, right=across, up=Y,
              principal=origin, width=width, height=1.5*width, resolution=[1024,1536],
              wide_box=[-480,-180,1312,2840], units="Nested card pixels at z-depth zero. Both views share the same lens.")
image = {k:project(p) for k,p in points.items()}
checks["bounds_xy"] = [np.min(list(image.values()),axis=0),np.max(list(image.values()),axis=0)]
checks["retained_xy"] = dict(deck=[34.14,0,989.86,1536],reward=[0,0,1024,1399.47])
checks["crown_to_contact"]=points["hair_crown"][1]
checks["eye_to_jaw"]=length(points["chin"]-points["L_eye"])
# Check tapered volumes, not just points down the middle of the limbs.
samples = []
for label, segment in bodies.items():
    for i,(f,w,d) in enumerate(segment["sections"]):
        center = segment["start"]*(1-f)+segment["end"]*f
        if "ring_centers" in segment:
            center = segment["ring_centers"][i]
        profile = [(cos(a),sin(a)) for a in np.arange(32)*np.pi/16]
        if segment.get("profile") == "flat sole":
            profile = [(-1,-1),(1,-1),(1,.4),(.72,1),(-.72,1),(-1,.4)]
        perimeter = [center+w*x*segment["width"]+d*y*segment["depth"] for x,y in profile]
        assert min(p[1] for p in perimeter) >= -1e-7, label
        samples.extend(project(p) for p in perimeter)
checks["volume_bounds_xy"] = [np.min(samples,axis=0),np.max(samples,axis=0)]
checks["camera_clearance"] = min(distance-depth@(p-target) for p in points.values())
figure = dict(subject=card,author="Club Manager director",pose_review=previous,
              volume_format="Loft consecutive cross sections. Rows are fraction, width radius, depth radius. Ellipses default. Explicit ring_centers replace axial centers. Flat sole has the normalized successive width-depth vertices listed in sole_profile.",
              sole_profile=[(-1,-1),(1,-1),(1,.4),(.72,1),(-.72,1),(-1,.4)],
              basis="Right handed. Y up, X court right, Z court front. Screen right and depth are specified in camera. L and R are Estelle's. Floor y=0.",
              lengths=dict(thigh=427,shin=477,upper_arm=266,forearm=239),
              concept=dict(file="assets/ui/plays/estelle_concept.jpg",
                           hash=digest(root/"assets/ui/plays/estelle_concept.jpg"),
                           source_y=dict(crown=122, chin=380, shoulders=465, hip=840,
                                         knee=1265, ankle=1745, toe=1910)),
              joints=points,axes=axes,volumes=bodies,camera=camera,
              projected_xy=image,checks=checks)


def numeric(x):
    if isinstance(x,dict):
        return {k:numeric(p) for k,p in x.items()}
    if isinstance(x,(list,tuple,np.ndarray)):
        return [numeric(p) for p in x]
    if isinstance(x,(float,np.floating)):
        return round(float(x),4)
    return x


if __name__ == "__main__":
    path = out/"figure.json"
    path.write_text(json.dumps(numeric(figure),indent=2)+"\n",encoding="utf8")
    print(digest(path),numeric(checks))
    for k in image:
        if k.endswith(("hip","knee","eye","elbow","shoulder","wrist","tip","ankle","mcp")):
            print(k,numeric(image[k]))
