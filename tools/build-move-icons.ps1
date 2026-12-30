# Rebuild only the nine additional Strikers' signature art. Requires Windows PowerShell.
using namespace System.Drawing
using namespace System.Drawing.Drawing2D
param([string]$PreviewPath)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$cardDir = Join-Path $PSScriptRoot '../assets/ui/art/cards'
$ink = [Color]::Black
$navy = [ColorTranslator]::FromHtml('#11172F')
$cream = [ColorTranslator]::FromHtml('#FFF6CD')
$palette = [ordered]@{
    Juno = '#45E3E2','#FF739C'
    Asher = '#FF6434','#FFBF28'
    Atlas = '#FFBA23','#64DDF6'
    Luna = '#FF5637','#FFD237'
    Drekar = '#23C68F','#FED038'
    AiMi = '#FF56B0','#50EFF8'
    Rune = '#8F69FF','#44E4F5'
    Zentaro = '#28DCC5','#F34762'
    Rasmus = '#BFEC36','#BA7AFF'
}
function Paint-Silhouette($color,$path,[single]$width) {
    $brush = [SolidBrush]::new($color)
    $g.FillPath($brush,$path)
    if($width -gt 0) {
        $pen = [Pen]::new($ink,[single][Math]::Max([double]$width,5.5 / $scale))
        $pen.LineJoin = [LineJoin]::Round
        $g.DrawPath($pen,$path)
        $pen.Dispose()
    }
    $path.Dispose()
    $brush.Dispose()
}
# Coordinates relative to the glyph center. A C introduces a cubic Bezier.
function Shape($color,[string]$data,$width=7) {
    $path = [GraphicsPath]::new()
    $v = $data.Split(' ')
    $x = [single]$v[0]
    $y = [single]$v[1]
    $i = 2
    while($i -lt $v.Length) {
        if($v[$i] -eq 'C') {
            $path.AddBezier($x,$y,[single]$v[$i+1],[single]$v[$i+2],[single]$v[$i+3],[single]$v[$i+4],[single]$v[$i+5],[single]$v[$i+6])
            $i += 7
        } else {
            $path.AddLine($x,$y,[single]$v[$i],[single]$v[$i+1])
            $i += 2
        }
        $x = [single]$v[$i-2]
        $y = [single]$v[$i-1]
    }
    $path.CloseFigure()
    Paint-Silhouette $color $path $width
}
function Disc($color,$x,$y,$rx,$ry,$width=7) {
    $path = [GraphicsPath]::new()
    $path.AddEllipse([single]($x-$rx),[single]($y-$ry),[single](2*$rx),[single](2*$ry))
    Paint-Silhouette $color $path $width
}
function Glyph($key,$x,$y,[single]$size=1,[single]$angle=0,[int]$tone=0) {
    $state = $g.Save()
    $g.TranslateTransform($x,$y)
    $g.RotateTransform($angle)
    $g.ScaleTransform($size,$size)
    $scale = $size
    $a = $colors[$tone]
    $b = $colors[($tone+1)%3]
    $c = $colors[($tone+2)%3]
    & $motifs[$key]
    $g.Restore($state)
}
$motifs = @{
    Blob = {
        Shape $a '-87 12 C -65 -45 -25 -40 4 -91 C 62 -90 99 -20 89 34 C 79 100 -103 112 -87 12'
        Disc $ink -26 15 9 18 0
        Disc $ink 27 15 9 18 0
        Shape $ink '-15 38 C -10 56 9 56 15 38 C 7 44 -7 44 -15 38' 0
        Disc $b 53 33 13 7 0
        Disc $b -52 33 13 7 0
    }
    Splash = {
        Shape $a '-99 45 C -75 37 -62 25 -72 -14 C -73 -44 -49 -39 -44 -16 C -32 10 -30 4 -25 -71 C -20 -110 10 -104 12 -70 C 9 -7 22 0 36 -27 C 62 -70 82 -44 70 -20 C 41 20 86 37 100 39 C 76 93 -69 92 -99 45'
    }
    Plate = {
        Shape $a '0 -98 87 -64 80 13 C 76 52 25 89 0 100 C -25 89 -76 52 -80 13 -87 -64'
        Shape $b '0 -69 61 -45 55 9 C 50 39 23 59 0 71 C -23 59 -50 39 -55 9 -61 -45'
    }
    Flame = {
        Shape $a '-75 8 C -76 -32 -34 -40 -38 -72 C -25 -70 -18 -55 -18 -40 C 12 -59 13 -86 11 -101 C 49 -89 70 -48 53 -14 C 69 -20 73 -33 72 -38 C 117 50 42 98 5 98 C -57 98 -98 56 -90 -20'
        Shape $b '-38 49 C -32 23 14 9 0 -31 C 54 4 56 70 8 84 C -21 84 -42 67 -38 49' 0
    }
    Star = {
        Shape $a '0 -100 25 -25 95 0 25 25 0 100 -25 25 -95 0 -25 -25'
    }
    Clock = {
        Disc $a 0 0 91 91
        Disc $navy 0 0 66 66
        Shape $b '-9 -56 9 -56 9 -6 50 14 41 31 -9 8' 0
        Disc $cream 0 0 13 13 4
    }
    Ring = {
        Disc $a 0 0 91 91
        Disc $navy 0 0 62 62
    }
    Orbit = {
        Shape $a '-100 0 C -100 -62 100 -62 100 0 C 95 -29 -95 -29 -100 0'
        Shape $a '100 0 C 100 62 -100 62 -100 0 C -95 29 95 29 100 0'
        Disc $b 63 27 18 18
    }
    Rocket = {
        Shape $a '-40 0 -70 30 -76 75 -31 53 31 53 76 75 70 30 40 0'
        Shape $b '-29 49 -15 87 0 72 14 100 32 49'
        Shape $c '-35 55 C -51 9 -47 -58 0 -103 C 47 -58 51 9 35 55'
        Shape $a '-33 -50 C -23 -74 -9 -96 0 -103 C 10 -94 24 -76 33 -50'
        Disc $a 0 1 20 20
    }
    Shell = {
        Shape $a '-45 55 -45 -20 C -45 -49 -20 -82 0 -98 C 20 -82 45 -49 45 -20 45 55'
        Shape $b '-46 6 46 6 46 76 -46 76'
        Shape $c '-53 66 53 66 53 88 -53 88'
    }
    Sight = {
        Disc $a 0 0 78 78
        Disc $navy 0 0 56 56
        for($i=0;$i -lt 4;$i++){
            Shape $a '-10 -98 10 -98 10 -42 -10 -42'
            $g.RotateTransform(90)
        }
        Disc $b 0 0 18 18
    }
    Eye = {
        Shape $a '-98 0 C -31 -84 31 -84 98 0 C 31 84 -31 84 -98 0'
        Disc $b 0 0 48 48
        Shape $ink '0 -45 C 27 -20 27 20 0 45 C -27 20 -27 -20 0 -45' 0
    }
    Cursor = {
        Shape $a '-64 -94 82 22 19 22 47 78 5 98 -23 39 -64 82'
    }
    Glitch = {
        Shape $a '-88 -59 -24 -59 -24 -82 34 -82 34 -59 84 -59 84 -20 45 -20 45 0 99 0 99 26 67 26 67 63 2 63 2 84 -48 84 -48 54 -91 54 -91 20 -48 20 -48 -7 -88 -7'
    }
    Moon = {
        Shape $a '42 -86 C -118 -144 -137 115 11 94 C 54 88 81 57 87 18 C 4 107 -67 -62 42 -86'
    }
    Ghost = {
        Shape $a '-93 77 C -52 28 -107 -68 -12 -90 C 89 -111 67 -7 96 60 41 39 35 90 -16 59 -47 92 -50 59'
        Shape $ink '-58 -26 -7 -12 C -14 14 -50 10 -58 -26' 0
        Shape $ink '53 -32 7 -12 C 15 14 50 4 53 -32' 0
    }
    Cut = {
        Shape $a '-82 86 C -81 43 -61 -48 85 -97 C 8 -42 -11 30 -18 72 -39 42'
    }
    Sword = {
        Shape $cream '-14 38 -14 -65 14 -101 14 38'
        Shape $a '-13 25 13 25 13 99 -13 99'
        Shape $b '-56 20 56 20 49 43 -49 43'
    }
    Hook = {
        Shape $a '-23 -96 15 -96 15 28 C 17 76 69 66 59 16 37 28 73 -54 101 16 87 10 C 114 116 -23 131 -23 32'
        Disc $b -4 -76 27 27
        Disc $ink -4 -76 9 9 0
    }
    Scythe = {
        Shape $b '-56 -73 -29 -73 -29 94 -56 94'
        Shape $a '-90 -51 C -14 -126 81 -74 94 48 C 41 -21 0 -34 -72 -6'
    }
    Bolt = {
        Shape $a '10 -97 75 -97 10 -12 58 -12 -66 100 -25 21 -76 21'
    }
    Plus = {
        Shape $a '-29 -90 29 -90 29 -29 90 -29 90 29 29 29 29 90 -29 90 -29 29 -90 29 -90 -29 -29 -29'
    }
    Speed = {
        Shape $a '-93 -40 28 -51 4 -26'
        Shape $a '-105 3 80 -11 56 16'
        Shape $a '-78 50 -1 34 -20 59'
    }
    Arrow = {
        Shape $a '-93 -30 3 -30 3 -74 95 0 3 74 3 30 -93 30'
    }
    Impact = {
        Shape $a '0 -102 22 -43 74 -79 59 -17 99 -1 52 23 77 78 19 50 -3 99 -27 50 -87 78 -58 18 -101 -8 -47 -31 -73 -75 -20 -52'
    }
    Pearl = { Disc $a 0 0 80 80 }
    Link = {
        Shape $a '-42 -50 C -42 -108 42 -108 42 -50 42 50 C 42 108 -42 108 -42 50'
        Shape $navy '-15 -50 C -15 -68 15 -68 15 -50 15 50 C 15 68 -15 68 -15 50'
    }
}
# Each glyph is positioned by center, scale, clockwise angle, and palette offset.
$art = [ordered]@{
    JunoBuddyToss = 'Speed -26 27 .86 -29 2,Blob 23 -8 .9 26'
    JunoBubbleWrap = 'Ring 0 0 1.1 0 1,Blob 0 1 .67,Star 64 60 .38'
    JunoDoubleScoop = 'Blob -40 36 .71 -24,Blob 41 -37 .71 21 1'
    JunoFamilyPicnic = 'Blob -55 -28 .53 -24 1,Blob 53 -18 .53 24 2,Blob 0 40 .68'
    JunoPuddleSkip = 'Splash 0 35 .95 0 1,Blob -15 -30 .72 30'
    JunoSquishStep = 'Speed -8 30 1 -9 1,Blob 23 -15 .8 45'
    JunoSplashBack = 'Splash 0 0 .95 -31,Cut 22 29 .84 49 2'
    JunoTrampoline = 'Orbit 0 55 1 -10 1,Arrow 3 -26 .78 -90,Star 72 -52 .3 2 2'
    JunoSnowCone = 'Blob 3 -22 .79 10,Star -53 41 .58 0 2'
    JunoIcePop = 'Shell 0 0 .92 34,Star 52 -11 .43 5 2'
    JunoColdSnap = 'Star 0 0 1.05,Star 0 0 .7 45 2,Star 0 0 .42 0 1'
    JunoPolarPlunge = 'Splash -8 33 .99 0 2,Blob 7 -37 .68 164'
    AsherShieldTap = 'Plate -10 3 .94 -11,Star 65 -44 .52 14 2'
    AsherHoldFast = 'Plate 0 0 1,Plus 0 -3 .46 0 2'
    AsherGatekeeper = 'Plate -33 0 .82 -16,Plate 31 0 .84 14 1'
    AsherIronHorizon = 'Plate 0 0 .98,Arrow 2 -4 .75 0 2'
    AsherShoulderGuard = 'Speed -28 0 .84 0 1,Plate 32 -4 .8 21'
    AsherEscort = 'Plate 0 -7 .94,Star 0 -12 .51 0 2'
    AsherBatteringRam = 'Arrow 0 0 1 0 1,Plate -36 0 .72 -19'
    AsherBreakthrough = 'Impact 0 0 1.05 0 1,Plate 0 0 .7 16'
    AsherHotRivet = 'Flame -22 18 .88 47,Shell 25 -18 .71 49 1'
    AsherBrandingIron = 'Flame 0 0 .98 -12,Sword 6 -4 .79 34'
    AsherFurnaceDoor = 'Plate 0 0 1 0 1,Flame 0 1 .61'
    AsherSolarFlare = 'Impact 0 0 1.04,Flame 3 0 .72 7 1'
    AtlasMassShift = 'Orbit 0 0 1 30,Star 2 -2 .74 12 1'
    AtlasOrbitBrake = 'Clock 0 0 1,Arrow -41 29 .56 180 1'
    AtlasPressureRing = 'Ring 0 0 1,Orbit 0 0 1 -36 1'
    AtlasEventHorizon = 'Pearl 0 0 .94,Orbit 0 0 1 -25 1,Star 0 0 .51 0 2'
    AtlasGuidingLight = 'Star -15 9 .93,Star 55 -54 .43 0 2'
    AtlasStarlight = 'Speed -29 32 .85 -45 1,Star 31 -21 .75 12'
    AtlasCelestialCover = 'Plate 0 0 1 0 1,Star 0 -3 .56 0 2'
    AtlasConstellation = 'Star 0 27 .79,Star -59 -49 .36 7 1,Star 52 -64 .43 0 2'
    AtlasLaunchWindow = 'Clock 0 0 .93,Star 52 44 .52 2 2'
    AtlasCometTail = 'Cut -9 9 .91 0 1,Star 48 -44 .6'
    AtlasSatellitePair = 'Orbit 0 0 1 -45,Star -40 28 .54 0 2,Star 39 -24 .52 0 1'
    AtlasSlingshot = 'Orbit 0 7 1 26 1,Arrow 0 -3 .87 -46'
    LunaBottleRocket = 'Rocket 0 0 .96 35'
    LunaRangeFinder = 'Sight 0 0 .98,Rocket 3 1 .5 24'
    LunaGuidedFlight = 'Cut -15 12 .89 11 1,Rocket 28 -29 .72 33'
    LunaMoonShot = 'Moon -15 -14 .92 0 1,Rocket 20 24 .72 53'
    LunaKickStart = 'Speed -27 15 .84 -8 1,Rocket 23 -3 .79 75'
    LunaAfterburner = 'Flame 0 0 .97 19,Bolt -10 3 .62 -11 2'
    LunaBlastOff = 'Splash 0 51 .77 0 1,Rocket 0 -17 .88'
    LunaCrashLanding = 'Impact 0 25 .84 0 1,Rocket -5 -18 .79 155'
    LunaSparkPlug = 'Shell -3 2 .84 -30,Bolt 15 -7 .68 0 1'
    LunaFlashPowder = 'Impact 0 0 1.03,Star -3 0 .84 15 1'
    LunaClusterBomb = 'Rocket -54 5 .58 -25,Rocket 53 6 .58 25,Rocket 0 -18 .76'
    LunaGroundZero = 'Sight 0 0 .98 0 1,Impact 0 0 .55'
    DrekarSlugRound = 'Shell 0 0 1 37'
    DrekarMuzzleCheck = 'Shell -22 28 .79 53,Impact 52 -52 .55 0 1'
    DrekarBuckshot = 'Shell -48 21 .62 -22,Shell 49 20 .62 22,Shell 0 -26 .72'
    DrekarFullChoke = 'Shell -43 11 .87 15,Shell 38 -6 .87 15 1'
    DrekarCloakShift = 'Moon -5 -4 .98 16,Eye 11 -3 .79 7 1'
    DrekarFlankRush = 'Speed -22 26 .86 -20 1,Cut 15 -8 .94 13'
    DrekarBlindSide = 'Eye -6 2 .97 -17,Cut 5 5 .91 5 1'
    DrekarPredatorDive = 'Arrow 0 4 .97 59,Eye -21 -21 .68 -18 1'
    DrekarScentTrail = 'Sight 0 0 1,Eye 0 0 .71 0 1'
    DrekarTarShot = 'Splash -8 26 .86 37,Pearl 43 -42 .61 0 1'
    DrekarBloodhound = 'Eye 0 0 1 0 1,Sight 0 0 .51'
    DrekarPackHunt = 'Eye -20 -42 .71 8,Eye 16 39 .78 -10 1'
    AiMiPing = 'Cursor -5 5 .93,Star 52 -54 .43 4 1'
    AiMiDoubleClick = 'Cursor 35 -32 .75 17 1,Cursor -35 26 .79 0'
    AiMiPacketBurst = 'Glitch 0 1 .92 0 1,Cursor 9 -2 .73 -4'
    AiMiAutoRepeat = 'Cursor 54 -32 .61 20 1,Cursor -4 -8 .7 20,Cursor -54 15 .67 20 2'
    AiMiCursorHop = 'Arrow 18 8 .91 -86 1,Cursor -28 12 .78'
    AiMiLagSpike = 'Glitch 0 0 .92,Bolt 2 0 1 0 2'
    AiMiSkipFrame = 'Speed -23 0 .88 0 1,Cursor 29 2 .82 82'
    AiMiHardReset = 'Impact 0 0 1,Glitch 0 0 .69 0 1'
    AiMiSpeedPatch = 'Speed -31 0 .8 -8 1,Plus 21 -7 .85'
    AiMiDataCut = 'Glitch 0 0 .88,Cut 8 -6 1 1 2'
    AiMiHotFix = 'Cursor 0 0 .92,Plus 55 42 .52 0 1'
    AiMiSystemUpdate = 'Ring 0 0 1 0 1,Arrow 0 -4 .77 -90'
    RuneShadowStep = 'Speed -26 21 .86 -7 1,Ghost 21 -9 .84 15'
    RuneDuskVeil = 'Moon -8 -7 1,Eye 9 -4 .69 0 1'
    RuneVoidLeap = 'Ghost 0 8 1 -14,Star 52 -52 .49 0 1'
    RuneEclipse = 'Pearl 5 -5 .89 0 1,Moon -5 0 1.05 17'
    RuneDarkThread = 'Eye 0 0 .94 -27,Cut 2 0 .96 114 1'
    RuneGloom = 'Splash 0 0 .95 183,Eye 0 -7 .69 0 1'
    RuneMidnightBell = 'Clock 0 0 .98 0 1,Moon -16 17 .83'
    RuneBlackout = 'Moon 0 0 1.01 175,Bolt -2 -2 .83 0 1'
    RuneShadeBolt = 'Ghost -9 10 .93 8,Bolt 40 -15 .75 0 1'
    RuneSplitImage = 'Moon -27 -19 .78,Moon 27 19 .78 180 1'
    RuneSecondSelf = 'Ghost -38 -21 .78 -7 1,Ghost 29 20 .8 17'
    RuneShadowChorus = 'Ghost 50 -36 .55 15 1,Ghost -49 -33 .55 -15 2,Ghost 0 41 .69'
    ZentaroFlashCut = 'Bolt -17 0 .9 0 1,Cut 20 0 .91'
    ZentaroBladeGuard = 'Plate 0 0 .98,Sword 0 0 .85 33'
    ZentaroPassingBlade = 'Speed -23 0 .86 0,Sword 20 0 .93 63'
    ZentaroFinalDraw = 'Impact 0 0 1.01 0 1,Sword 0 0 .99 46'
    ZentaroSteelArc = 'Cut 1 1 1 9,Star 38 28 .45 12 2'
    ZentaroFootwork = 'Arrow 2 10 .95 -19,Cut 1 -9 .76 25 2'
    ZentaroCrossCut = 'Sword 0 0 .97 -43,Sword 0 0 .97 43 1'
    ZentaroThousandPetals = 'Cut 0 0 .96,Cut 0 0 .96 90 1,Cut 0 0 .96 180,Cut 0 0 .96 270 1,Star 0 0 .48 0 2'
    ZentaroWindArc = 'Moon 0 2 1 -37,Cut 21 0 .76 -16 2'
    ZentaroRisingGust = 'Splash 0 19 .86 0,Sword 4 -8 .95 15'
    ZentaroTwinGale = 'Cut -26 -12 .83 0,Cut 26 12 .83 0 2'
    ZentaroTyphoon = 'Orbit 0 -6 1 -28,Sword 0 0 .99 7'
    RasmusHookSweep = 'Hook -16 4 1 29'
    RasmusReelIn = 'Arrow 1 2 .88 179 1,Hook 5 0 .95 -29'
    RasmusSickleTwist = 'Moon -9 -5 .95 8 1,Scythe 10 8 .86 -24'
    RasmusDeathGrip = 'Impact 0 0 1 0 1,Hook -23 0 .84'
    RasmusSharpEnd = 'Scythe 0 0 1 26'
    RasmusClosingTime = 'Speed -30 12 .78 5 1,Hook 13 0 .91 48'
    RasmusHarvest = 'Scythe -12 -6 .86,Scythe 12 6 .86 180 1'
    RasmusSeverance = 'Bolt -17 6 .84 20,Scythe 14 0 .97 -16 1'
    RasmusFinePrint = 'Sight 0 0 .99,Hook -18 -3 .68 9 1'
    RasmusFastTrack = 'Speed -29 5 .78 0 1,Arrow 22 0 .89 -17'
    RasmusLiquidate = 'Cut 0 -5 .96 4 1,Hook -7 0 .86 153'
    RasmusCollectionDay = 'Link -38 38 .78 46 1,Link 38 -38 .78 46,Star -55 -53 .44 2 2'
}
if ($art.Count -ne 108) { throw 'Incomplete expansion icon set.' }
if ($PreviewPath) {
    $preview = [Bitmap]::new(960,720)
    $sheet = [Graphics]::FromImage($preview)
    $sheet.InterpolationMode = [InterpolationMode]::HighQualityBicubic
}
$index = 0
foreach ($id in $art.Keys) {
    $striker = $palette.Keys | Where-Object { $id.StartsWith($_) }
    $colors = @([ColorTranslator]::FromHtml($palette[$striker][0]),[ColorTranslator]::FromHtml($palette[$striker][1]),$cream)
    $snake = ($id -creplace '([A-Z])','_$1').TrimStart('_').ToLowerInvariant()
    $bmp = [Bitmap]::new(256,256)
    $g = [Graphics]::FromImage($bmp)
    $g.Clear($navy)
    $g.SmoothingMode = [SmoothingMode]::AntiAlias
    $g.TranslateTransform(128,128)
    foreach($layer in $art[$id].Split(',')) {
        $spec = $layer.Split(' ')
        Glyph @spec
    }
    $bmp.Save((Join-Path $cardDir "$snake.png"),[Imaging.ImageFormat]::Png)
    if($PreviewPath) {
        $sheet.DrawImage($bmp,[int](($index%12)*80),[int]([Math]::Floor($index/12)*80),80,80)
    }
    $index++
    $g.Dispose()
    $bmp.Dispose()
}
if($PreviewPath) {
    $preview.Save($PreviewPath,[Imaging.ImageFormat]::Png)
    $sheet.Dispose()
    $preview.Dispose()
}
Write-Output "Built $index move icons."
