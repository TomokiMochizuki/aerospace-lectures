# Generate a sample ORTS NDJSON recording for the triad-quest browser tool.
#
# Produces tools/triad-quest/orts-plugin/sample.ndjson with the same v=1
# schema the Rust plugin emits, using the same Meeus low-precision sun
# ephemeris and the same passive-Hamilton attitude convention
# (b_body = q (0,r) q*, with q = [qx, qy, qz, qw]).
#
# This file is the source-of-truth for the shipped sample. Re-run with
#   pwsh -NoProfile -ExecutionPolicy Bypass -File generate-sample.ps1
# to refresh sample.ndjson after editing parameters below.

$ErrorActionPreference = 'Stop'
$OutPath = Join-Path $PSScriptRoot 'sample.ndjson'

# ----- Scenario parameters --------------------------------------------------
$NumFrames    = 180        # 3 minutes at 1 Hz
$DtSec        = 1.0
$JdStart      = 2460676.5  # 2025-01-01 00:00:00 UTC
$J2000Jd      = 2451545.0

# Truth attitude: rotation about fixed axis nHat by angle theta(t) = th0 + thRate * t
$NHatRaw      = [double[]](0.3, 0.5, 0.8)
$Theta0Deg    = 10.0
$ThetaRateDps = 0.5

# Orbit (drives the synthetic mag-field reference direction)
$MuEarth      = 398600.4418
$AltKm        = 500.0
$EarthRadKm   = 6371.0
$IncDeg       = 51.6

# Centered tilted dipole (IGRF-13-ish geomagnetic north pole)
$DipoleLatDeg = 80.65
$DipoleLonDeg = -72.68

$D2R = [Math]::PI / 180.0

# ----- Math helpers ---------------------------------------------------------
# All helpers take and return [double[]] of length 3 (or 4 for quaternions)
# to dodge PowerShell's array-unwrapping behavior.

function Vec3 ([double]$x, [double]$y, [double]$z) {
    return [double[]]($x, $y, $z)
}

function Quat ([double]$x, [double]$y, [double]$z, [double]$w) {
    return [double[]]($x, $y, $z, $w)
}

function Norm3 ([double[]]$v) {
    [double]$n = [Math]::Sqrt($v[0]*$v[0] + $v[1]*$v[1] + $v[2]*$v[2])
    if ($n -lt 1e-15) { return Vec3 1.0 0.0 0.0 }
    return Vec3 ($v[0]/$n) ($v[1]/$n) ($v[2]/$n)
}

function Dot3 ([double[]]$a, [double[]]$b) {
    return [double]($a[0]*$b[0] + $a[1]*$b[1] + $a[2]*$b[2])
}

# Meeus low-precision sun direction in ECI. Mirrors sun_direction_eci() in
# src/lib.rs to within ~0.01°.
function SunEci ([double]$jd) {
    [double]$t  = ($jd - $J2000Jd) / 36525.0
    [double]$L0Deg = (280.46646 + $t * (36000.76983 + $t * 0.0003032))
    $L0Deg = $L0Deg - 360.0 * [Math]::Floor($L0Deg / 360.0)
    [double]$MDeg  = (357.52911 + $t * (35999.05029 - $t * 0.0001537))
    $MDeg  = $MDeg - 360.0 * [Math]::Floor($MDeg / 360.0)
    [double]$M     = $MDeg * $D2R
    [double]$C     = (1.914602 - $t * (0.004817 + $t * 0.000014)) * [Math]::Sin($M) `
                   + (0.019993 - 0.000101 * $t) * [Math]::Sin(2.0 * $M) `
                   + 0.000289 * [Math]::Sin(3.0 * $M)
    [double]$lon   = ($L0Deg + $C) * $D2R
    [double]$eps   = (23.0 + (26.0 + 21.448 / 60.0) / 60.0 `
                      - (46.8150 * $t + 0.00059 * $t * $t - 0.001813 * $t * $t * $t) / 3600.0) * $D2R
    [double]$cl = [Math]::Cos($lon); [double]$sl = [Math]::Sin($lon)
    return Vec3 $cl ($sl * [Math]::Cos($eps)) ($sl * [Math]::Sin($eps))
}

# Hamilton quaternion product p (x) q with [x, y, z, w] storage order.
function QMul ([double[]]$p, [double[]]$q) {
    [double]$px=$p[0]; [double]$py=$p[1]; [double]$pz=$p[2]; [double]$pw=$p[3]
    [double]$qx=$q[0]; [double]$qy=$q[1]; [double]$qz=$q[2]; [double]$qw=$q[3]
    return Quat `
        ($pw*$qx + $px*$qw + $py*$qz - $pz*$qy) `
        ($pw*$qy - $px*$qz + $py*$qw + $pz*$qx) `
        ($pw*$qz + $px*$qy - $py*$qx + $pz*$qw) `
        ($pw*$qw - $px*$qx - $py*$qy - $pz*$qz)
}

function QConj ([double[]]$q) {
    return Quat (-$q[0]) (-$q[1]) (-$q[2]) $q[3]
}

# Rotate vector v by quaternion q: q (x) (0,v) (x) q*. Matches the Rust
# plugin's "passive Hamilton" convention (b_body = A(q) r_inertial).
function QRot ([double[]]$q, [double[]]$v) {
    [double[]]$pv = Quat $v[0] $v[1] $v[2] 0.0
    [double[]]$step1 = QMul $q $pv
    [double[]]$step2 = QMul $step1 (QConj $q)
    return Vec3 $step2[0] $step2[1] $step2[2]
}

function AxisAngleQ ([double[]]$axis, [double]$angleRad) {
    [double]$h = $angleRad * 0.5
    [double]$s = [Math]::Sin($h); [double]$c = [Math]::Cos($h)
    return Quat ($axis[0]*$s) ($axis[1]*$s) ($axis[2]*$s) $c
}

# Centered tilted-dipole reference direction (unit vector) at ECI position r.
# B_dir ∝ 3 (m̂·r̂) r̂ - m̂, normalized.
function MagEci ([double[]]$rEci) {
    [double[]]$rHat = Norm3 $rEci
    [double]$colat = (90.0 - $DipoleLatDeg) * $D2R
    [double]$sd = [Math]::Sin($colat)
    [double]$cd = [Math]::Cos($colat)
    [double[]]$mHat = Vec3 `
        ($sd * [Math]::Cos($DipoleLonDeg * $D2R)) `
        ($sd * [Math]::Sin($DipoleLonDeg * $D2R)) `
        $cd
    [double]$dotMr = Dot3 $mHat $rHat
    [double[]]$b = Vec3 `
        (3.0 * $dotMr * $rHat[0] - $mHat[0]) `
        (3.0 * $dotMr * $rHat[1] - $mHat[1]) `
        (3.0 * $dotMr * $rHat[2] - $mHat[2])
    return Norm3 $b
}

# ----- Generate frames ------------------------------------------------------
[double[]]$nHat = Norm3 $NHatRaw

[double]$a       = $EarthRadKm + $AltKm
[double]$nOrb    = [Math]::Sqrt($MuEarth / ($a * $a * $a))
[double]$cosInc  = [Math]::Cos($IncDeg * $D2R)
[double]$sinInc  = [Math]::Sin($IncDeg * $D2R)

$inv = [System.Globalization.CultureInfo]::InvariantCulture
$writer = [System.IO.StreamWriter]::new($OutPath, $false, [System.Text.UTF8Encoding]::new($false))
try {
    for ($k = 0; $k -lt $NumFrames; $k++) {
        [double]$tStep = $k * $DtSec
        [double]$jd    = $JdStart + $tStep / 86400.0
        [double]$tJ2000Sec = ($jd - $J2000Jd) * 86400.0

        [double]$thetaRad = ($Theta0Deg + $ThetaRateDps * $tStep) * $D2R
        [double[]]$qTruth = AxisAngleQ $nHat $thetaRad

        [double[]]$rSunEci = SunEci $jd

        [double]$nu = $nOrb * $tStep
        [double]$cosNu = [Math]::Cos($nu); [double]$sinNu = [Math]::Sin($nu)
        [double[]]$satEci = Vec3 `
            ($a * $cosNu) `
            ($a * $sinNu * $cosInc) `
            ($a * $sinNu * $sinInc)
        [double[]]$rMagEci = MagEci $satEci

        [double[]]$bSunBody = QRot $qTruth $rSunEci
        [double[]]$bMagBody = QRot $qTruth $rMagEci

        $line = '{"v":1,"t":' + $tJ2000Sec.ToString('F6', $inv) `
              + ',"jd":'      + $jd.ToString('F9', $inv) `
              + ',"r_sun_eci":[' + $rSunEci[0].ToString('F6', $inv) + ',' + $rSunEci[1].ToString('F6', $inv) + ',' + $rSunEci[2].ToString('F6', $inv) + ']' `
              + ',"r_mag_eci":[' + $rMagEci[0].ToString('F6', $inv) + ',' + $rMagEci[1].ToString('F6', $inv) + ',' + $rMagEci[2].ToString('F6', $inv) + ']' `
              + ',"b_sun_body":[' + $bSunBody[0].ToString('F6', $inv) + ',' + $bSunBody[1].ToString('F6', $inv) + ',' + $bSunBody[2].ToString('F6', $inv) + ']' `
              + ',"b_mag_body":[' + $bMagBody[0].ToString('F6', $inv) + ',' + $bMagBody[1].ToString('F6', $inv) + ',' + $bMagBody[2].ToString('F6', $inv) + ']' `
              + ',"q_truth":[' + $qTruth[0].ToString('F6', $inv) + ',' + $qTruth[1].ToString('F6', $inv) + ',' + $qTruth[2].ToString('F6', $inv) + ',' + $qTruth[3].ToString('F6', $inv) + ']}'
        $writer.WriteLine($line)
    }
}
finally {
    $writer.Dispose()
}

Write-Host "Wrote $NumFrames frames to $OutPath"
