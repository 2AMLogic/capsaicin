* BSIM4 non-saturation coefficient (5.6.2) `a2` outside 0.01 to 1 on an unchecked card (`paramchk = 0`): negative, and
* above 2. The oracle's parameter check does not run, so the card's value is the coefficient lambda of `Vdsat`, of `Vdseff`
* and of the saturation Early voltage (5.8.4). Under a negative lambda, or one above 2 without a resistance, that Early
* voltage is negative: the channel-length modulation lowers the current as the drain rises, and `gds` changes sign. The DC
* core forms the same quantities with no new equation (`docs/bsim4.md`). The oracle solves the point as long as the operand
* of the modulation's logarithm, `1 + Cclm (Vds - Vdseff) / VAsat`, is positive, and has no operating point where it is not:
* at zero, just below it and across the overdrive that zeros the gate-dependent expression (`aborted/a2_zero.sp`,
* `aborted/a2_negative.sp`, `aborted/a2_negative_operand.sp`, `aborted/a2_gate_crossing.sp`), and at 2 exactly without a
* resistance, where the Early voltage is infinite (`aborted/a2_two.sp`). The core refuses those points by `a2`. Every
* instance here is a point the oracle solves at all three temperatures.
* The cards, each at one geometry: `na0` (-0.5 with the internal resistance `rdsw = 200`) at saturation, in the linear
* region, in subthreshold, at a high gate bias, at a reverse body bias, at a high drain bias, at a low drain bias and in
* reverse operation; `na1` the same without the resistance, where `gds` is negative in saturation; `na2` (-0.1), `na3`
* (-0.05), where `gds` is negative at five of its six biases, and `na5` (-2), with the resistance; `na4` (-5) without it;
* `na8` (-0.1) without the resistance, at the three biases the oracle solves; `na6` (2.1) and `na7` (3), above one, where
* the Early voltage turns negative beyond 2; `nb1` with `a1 = 0.1` and `a2 = -0.5`, negative below the overdrive that
* zeros the linear expression and positive above it; `nb2` with `a1 = 0.5`, on both sides of the band where the oracle has
* no operating point; `nb3` with `a1 = -0.1`, solved in the linear region at a high gate bias alone, and `nb6` the same
* with the resistance at one gate bias; `nb4` with `a1 = 0.1` and `a2 = 0`, positive at every overdrive; `nb5` with
* `a1 = 0.1` and `a2 = -0.01`; `nc0`, a p-channel card at the mirrored biases; `nc1` and `nc2` on the 4.6 line; `nd0`
* with `pclm`, `pvag` and DIBL; `nd1` with impact ionisation; `nd2` with the external resistance (`rdsmod = 1`); `nd3` on
* four fingers with `m = 3`; `nd4` on a short and narrow device and `nd6` narrower still; `nd5` at `mobmod = 1`.
* This deck runs at 125 C. `nonsaturation_negative_temperature.sp` and `nonsaturation_negative_cold.sp` repeat its
* instances at 125 C and -40 C.
* reltol: 2e-4
.model na0 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=-0.5 rdsw=200
.model na1 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=-0.5 rdsw=0
.model na2 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=-0.1 rdsw=200
.model na3 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=-0.05 rdsw=200
.model na4 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=-5 rdsw=0
.model na5 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=-2 rdsw=200
.model na6 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=2.1 rdsw=0
.model na7 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=3 rdsw=0
.model na8 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=-0.1 rdsw=0
.model nb1 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a1=0.1 a2=-0.5 rdsw=0
.model nb2 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a1=0.5 a2=-0.5 rdsw=0
.model nb3 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a1=-0.1 a2=-0.5 rdsw=0
.model nb4 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a1=0.1 a2=0 rdsw=0
.model nb5 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a1=0.1 a2=-0.01 rdsw=0
.model nb6 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a1=-0.1 a2=-0.5 rdsw=200
.model nc0 pmos level=54 version=4.5 vth0=-0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=-0.5 rdsw=200
.model nc1 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=-0.5 rdsw=200
.model nc2 nmos level=54 version=4.6 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=-0.5 rdsw=0
.model nd0 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=-0.5 rdsw=200 pclm=1.3 pvag=0.5 pdiblc1=0.01 pdiblc2=0.005
.model nd1 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=-0.5 rdsw=200 alpha0=1e-6 beta0=10
.model nd2 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=-0.5 rdsmod=1 rsw=200 rdw=200 rswmin=0 rdwmin=0
.model nd3 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=-0.5 rdsw=200
.model nd4 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=-0.5 rdsw=200
.model nd6 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=-0.5 rdsw=200
.model nd5 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ub=0 ud=0 up=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=0.5 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 a2=-0.5 rdsw=200 mobmod=1 ua=1e-9 uc=-1e-10
m1 d1 g1 0 b1 na0 w=10u l=1u
vd1 d1 0 3
vg1 g1 0 1.5
vb1 b1 0 0
m2 d2 g2 0 b2 na0 w=10u l=1u
vd2 d2 0 0.5
vg2 g2 0 1.5
vb2 b2 0 0
m3 d3 g3 0 b3 na0 w=10u l=1u
vd3 d3 0 3
vg3 g3 0 0.3
vb3 b3 0 0
m4 d4 g4 0 b4 na0 w=10u l=1u
vd4 d4 0 3
vg4 g4 0 3
vb4 b4 0 0
m5 d5 g5 0 b5 na0 w=10u l=1u
vd5 d5 0 3
vg5 g5 0 1.5
vb5 b5 0 -1.5
m6 d6 g6 0 b6 na0 w=10u l=1u
vd6 d6 0 5
vg6 g6 0 1.5
vb6 b6 0 0
m7 d7 g7 0 b7 na0 w=10u l=1u
vd7 d7 0 0.05
vg7 g7 0 1.5
vb7 b7 0 0
m8 d8 g8 0 b8 na0 w=10u l=1u
vd8 d8 0 -0.5
vg8 g8 0 1.5
vb8 b8 0 0
m9 d9 g9 0 b9 na1 w=10u l=1u
vd9 d9 0 3
vg9 g9 0 1.5
vb9 b9 0 0
m10 d10 g10 0 b10 na1 w=10u l=1u
vd10 d10 0 0.5
vg10 g10 0 1.5
vb10 b10 0 0
m11 d11 g11 0 b11 na1 w=10u l=1u
vd11 d11 0 3
vg11 g11 0 0.3
vb11 b11 0 0
m12 d12 g12 0 b12 na1 w=10u l=1u
vd12 d12 0 3
vg12 g12 0 3
vb12 b12 0 0
m13 d13 g13 0 b13 na1 w=10u l=1u
vd13 d13 0 3
vg13 g13 0 1.5
vb13 b13 0 -1.5
m14 d14 g14 0 b14 na1 w=10u l=1u
vd14 d14 0 5
vg14 g14 0 1.5
vb14 b14 0 0
m15 d15 g15 0 b15 na1 w=10u l=1u
vd15 d15 0 0.05
vg15 g15 0 1.5
vb15 b15 0 0
m16 d16 g16 0 b16 na1 w=10u l=1u
vd16 d16 0 -0.5
vg16 g16 0 1.5
vb16 b16 0 0
m17 d17 g17 0 b17 na2 w=10u l=1u
vd17 d17 0 3
vg17 g17 0 1.5
vb17 b17 0 0
m18 d18 g18 0 b18 na2 w=10u l=1u
vd18 d18 0 0.5
vg18 g18 0 1.5
vb18 b18 0 0
m19 d19 g19 0 b19 na2 w=10u l=1u
vd19 d19 0 3
vg19 g19 0 0.3
vb19 b19 0 0
m20 d20 g20 0 b20 na2 w=10u l=1u
vd20 d20 0 3
vg20 g20 0 3
vb20 b20 0 0
m21 d21 g21 0 b21 na2 w=10u l=1u
vd21 d21 0 3
vg21 g21 0 1.5
vb21 b21 0 -1.5
m22 d22 g22 0 b22 na2 w=10u l=1u
vd22 d22 0 5
vg22 g22 0 1.5
vb22 b22 0 0
m23 d23 g23 0 b23 na3 w=10u l=1u
vd23 d23 0 3
vg23 g23 0 1.5
vb23 b23 0 0
m24 d24 g24 0 b24 na3 w=10u l=1u
vd24 d24 0 0.5
vg24 g24 0 1.5
vb24 b24 0 0
m25 d25 g25 0 b25 na3 w=10u l=1u
vd25 d25 0 3
vg25 g25 0 0.3
vb25 b25 0 0
m26 d26 g26 0 b26 na3 w=10u l=1u
vd26 d26 0 3
vg26 g26 0 3
vb26 b26 0 0
m27 d27 g27 0 b27 na3 w=10u l=1u
vd27 d27 0 3
vg27 g27 0 1.5
vb27 b27 0 -1.5
m28 d28 g28 0 b28 na3 w=10u l=1u
vd28 d28 0 5
vg28 g28 0 1.5
vb28 b28 0 0
m29 d29 g29 0 b29 na4 w=10u l=1u
vd29 d29 0 3
vg29 g29 0 1.5
vb29 b29 0 0
m30 d30 g30 0 b30 na4 w=10u l=1u
vd30 d30 0 0.5
vg30 g30 0 1.5
vb30 b30 0 0
m31 d31 g31 0 b31 na4 w=10u l=1u
vd31 d31 0 3
vg31 g31 0 0.3
vb31 b31 0 0
m32 d32 g32 0 b32 na4 w=10u l=1u
vd32 d32 0 3
vg32 g32 0 3
vb32 b32 0 0
m33 d33 g33 0 b33 na4 w=10u l=1u
vd33 d33 0 3
vg33 g33 0 1.5
vb33 b33 0 -1.5
m34 d34 g34 0 b34 na4 w=10u l=1u
vd34 d34 0 5
vg34 g34 0 1.5
vb34 b34 0 0
m35 d35 g35 0 b35 na5 w=10u l=1u
vd35 d35 0 3
vg35 g35 0 1.5
vb35 b35 0 0
m36 d36 g36 0 b36 na5 w=10u l=1u
vd36 d36 0 0.5
vg36 g36 0 1.5
vb36 b36 0 0
m37 d37 g37 0 b37 na5 w=10u l=1u
vd37 d37 0 3
vg37 g37 0 0.3
vb37 b37 0 0
m38 d38 g38 0 b38 na5 w=10u l=1u
vd38 d38 0 3
vg38 g38 0 3
vb38 b38 0 0
m39 d39 g39 0 b39 na5 w=10u l=1u
vd39 d39 0 3
vg39 g39 0 1.5
vb39 b39 0 -1.5
m40 d40 g40 0 b40 na5 w=10u l=1u
vd40 d40 0 5
vg40 g40 0 1.5
vb40 b40 0 0
m41 d41 g41 0 b41 na6 w=10u l=1u
vd41 d41 0 3
vg41 g41 0 1.5
vb41 b41 0 0
m42 d42 g42 0 b42 na6 w=10u l=1u
vd42 d42 0 0.5
vg42 g42 0 1.5
vb42 b42 0 0
m43 d43 g43 0 b43 na6 w=10u l=1u
vd43 d43 0 3
vg43 g43 0 0.3
vb43 b43 0 0
m44 d44 g44 0 b44 na6 w=10u l=1u
vd44 d44 0 3
vg44 g44 0 3
vb44 b44 0 0
m45 d45 g45 0 b45 na6 w=10u l=1u
vd45 d45 0 3
vg45 g45 0 1.5
vb45 b45 0 -1.5
m46 d46 g46 0 b46 na6 w=10u l=1u
vd46 d46 0 0.05
vg46 g46 0 1.5
vb46 b46 0 0
m47 d47 g47 0 b47 na7 w=10u l=1u
vd47 d47 0 3
vg47 g47 0 1.5
vb47 b47 0 0
m48 d48 g48 0 b48 na7 w=10u l=1u
vd48 d48 0 0.5
vg48 g48 0 1.5
vb48 b48 0 0
m49 d49 g49 0 b49 na7 w=10u l=1u
vd49 d49 0 3
vg49 g49 0 0.3
vb49 b49 0 0
m50 d50 g50 0 b50 na7 w=10u l=1u
vd50 d50 0 0.05
vg50 g50 0 1.5
vb50 b50 0 0
m51 d51 g51 0 b51 na8 w=10u l=1u
vd51 d51 0 0.5
vg51 g51 0 1.5
vb51 b51 0 0
m52 d52 g52 0 b52 na8 w=10u l=1u
vd52 d52 0 0.05
vg52 g52 0 1.5
vb52 b52 0 0
m53 d53 g53 0 b53 na8 w=10u l=1u
vd53 d53 0 3
vg53 g53 0 3
vb53 b53 0 0
m54 d54 g54 0 b54 nb1 w=10u l=1u
vd54 d54 0 3
vg54 g54 0 1.5
vb54 b54 0 0
m55 d55 g55 0 b55 nb1 w=10u l=1u
vd55 d55 0 0.5
vg55 g55 0 1.5
vb55 b55 0 0
m56 d56 g56 0 b56 nb1 w=10u l=1u
vd56 d56 0 3
vg56 g56 0 0.3
vb56 b56 0 0
m57 d57 g57 0 b57 nb1 w=10u l=1u
vd57 d57 0 3
vg57 g57 0 3
vb57 b57 0 0
m58 d58 g58 0 b58 nb1 w=10u l=1u
vd58 d58 0 3
vg58 g58 0 1.5
vb58 b58 0 -1.5
m59 d59 g59 0 b59 nb1 w=10u l=1u
vd59 d59 0 3
vg59 g59 0 0.9
vb59 b59 0 0
m60 d60 g60 0 b60 nb1 w=10u l=1u
vd60 d60 0 3
vg60 g60 0 5
vb60 b60 0 0
m61 d61 g61 0 b61 nb2 w=10u l=1u
vd61 d61 0 3
vg61 g61 0 0.3
vb61 b61 0 0
m62 d62 g62 0 b62 nb2 w=10u l=1u
vd62 d62 0 3
vg62 g62 0 1.5
vb62 b62 0 0
m63 d63 g63 0 b63 nb2 w=10u l=1u
vd63 d63 0 3
vg63 g63 0 5
vb63 b63 0 0
m64 d64 g64 0 b64 nb2 w=10u l=1u
vd64 d64 0 0.5
vg64 g64 0 1.5
vb64 b64 0 0
m65 d65 g65 0 b65 nb2 w=10u l=1u
vd65 d65 0 3
vg65 g65 0 0.5
vb65 b65 0 0
m66 d66 g66 0 b66 nb3 w=10u l=1u
vd66 d66 0 0.5
vg66 g66 0 4
vb66 b66 0 0
m67 d67 g67 0 b67 nb3 w=10u l=1u
vd67 d67 0 0.5
vg67 g67 0 5
vb67 b67 0 0
m68 d68 g68 0 b68 nb4 w=10u l=1u
vd68 d68 0 3
vg68 g68 0 1.5
vb68 b68 0 0
m69 d69 g69 0 b69 nb4 w=10u l=1u
vd69 d69 0 0.5
vg69 g69 0 1.5
vb69 b69 0 0
m70 d70 g70 0 b70 nb4 w=10u l=1u
vd70 d70 0 3
vg70 g70 0 0.3
vb70 b70 0 0
m71 d71 g71 0 b71 nb4 w=10u l=1u
vd71 d71 0 3
vg71 g71 0 3
vb71 b71 0 0
m72 d72 g72 0 b72 nb4 w=10u l=1u
vd72 d72 0 3
vg72 g72 0 1.5
vb72 b72 0 -1.5
m73 d73 g73 0 b73 nb4 w=10u l=1u
vd73 d73 0 3
vg73 g73 0 5
vb73 b73 0 0
m74 d74 g74 0 b74 nb5 w=10u l=1u
vd74 d74 0 3
vg74 g74 0 0.5
vb74 b74 0 0
m75 d75 g75 0 b75 nb5 w=10u l=1u
vd75 d75 0 3
vg75 g75 0 1.5
vb75 b75 0 0
m76 d76 g76 0 b76 nb5 w=10u l=1u
vd76 d76 0 0.5
vg76 g76 0 0.9
vb76 b76 0 0
m77 d77 g77 0 b77 nb5 w=10u l=1u
vd77 d77 0 3
vg77 g77 0 3
vb77 b77 0 0
m78 d78 g78 0 b78 nb5 w=10u l=1u
vd78 d78 0 3
vg78 g78 0 1.5
vb78 b78 0 -1.5
m79 d79 g79 0 b79 nb6 w=10u l=1u
vd79 d79 0 0.5
vg79 g79 0 5
vb79 b79 0 0
m80 d80 g80 0 b80 nc0 w=10u l=1u
vd80 d80 0 -3
vg80 g80 0 -1.5
vb80 b80 0 0
m81 d81 g81 0 b81 nc0 w=10u l=1u
vd81 d81 0 -0.5
vg81 g81 0 -1.5
vb81 b81 0 0
m82 d82 g82 0 b82 nc0 w=10u l=1u
vd82 d82 0 -3
vg82 g82 0 -0.3
vb82 b82 0 0
m83 d83 g83 0 b83 nc0 w=10u l=1u
vd83 d83 0 -3
vg83 g83 0 -3
vb83 b83 0 0
m84 d84 g84 0 b84 nc0 w=10u l=1u
vd84 d84 0 -3
vg84 g84 0 -1.5
vb84 b84 0 1.5
m85 d85 g85 0 b85 nc0 w=10u l=1u
vd85 d85 0 -5
vg85 g85 0 -1.5
vb85 b85 0 0
m86 d86 g86 0 b86 nc1 w=10u l=1u
vd86 d86 0 3
vg86 g86 0 1.5
vb86 b86 0 0
m87 d87 g87 0 b87 nc1 w=10u l=1u
vd87 d87 0 0.5
vg87 g87 0 1.5
vb87 b87 0 0
m88 d88 g88 0 b88 nc1 w=10u l=1u
vd88 d88 0 3
vg88 g88 0 0.3
vb88 b88 0 0
m89 d89 g89 0 b89 nc1 w=10u l=1u
vd89 d89 0 3
vg89 g89 0 3
vb89 b89 0 0
m90 d90 g90 0 b90 nc1 w=10u l=1u
vd90 d90 0 3
vg90 g90 0 1.5
vb90 b90 0 -1.5
m91 d91 g91 0 b91 nc2 w=10u l=1u
vd91 d91 0 3
vg91 g91 0 1.5
vb91 b91 0 0
m92 d92 g92 0 b92 nc2 w=10u l=1u
vd92 d92 0 0.5
vg92 g92 0 1.5
vb92 b92 0 0
m93 d93 g93 0 b93 nc2 w=10u l=1u
vd93 d93 0 3
vg93 g93 0 0.3
vb93 b93 0 0
m94 d94 g94 0 b94 nd0 w=10u l=1u
vd94 d94 0 3
vg94 g94 0 1.5
vb94 b94 0 0
m95 d95 g95 0 b95 nd0 w=10u l=1u
vd95 d95 0 0.5
vg95 g95 0 1.5
vb95 b95 0 0
m96 d96 g96 0 b96 nd0 w=10u l=1u
vd96 d96 0 3
vg96 g96 0 1.5
vb96 b96 0 -1.5
m97 d97 g97 0 b97 nd0 w=10u l=1u
vd97 d97 0 0.05
vg97 g97 0 1.5
vb97 b97 0 0
m98 d98 g98 0 b98 nd1 w=10u l=1u
vd98 d98 0 3
vg98 g98 0 1.5
vb98 b98 0 0
m99 d99 g99 0 b99 nd1 w=10u l=1u
vd99 d99 0 5
vg99 g99 0 1.5
vb99 b99 0 0
m100 d100 g100 0 b100 nd1 w=10u l=1u
vd100 d100 0 3
vg100 g100 0 1.5
vb100 b100 0 -1.5
m101 d101 g101 0 b101 nd2 w=10u l=1u
vd101 d101 0 3
vg101 g101 0 1.5
vb101 b101 0 0
m102 d102 g102 0 b102 nd2 w=10u l=1u
vd102 d102 0 0.5
vg102 g102 0 1.5
vb102 b102 0 0
m103 d103 g103 0 b103 nd2 w=10u l=1u
vd103 d103 0 0.05
vg103 g103 0 1.5
vb103 b103 0 0
m104 d104 g104 0 b104 nd3 w=1u l=1u nf=4 m=3
vd104 d104 0 3
vg104 g104 0 1.5
vb104 b104 0 0
m105 d105 g105 0 b105 nd3 w=1u l=1u nf=4 m=3
vd105 d105 0 0.5
vg105 g105 0 1.5
vb105 b105 0 0
m106 d106 g106 0 b106 nd3 w=1u l=1u nf=4 m=3
vd106 d106 0 5
vg106 g106 0 1.5
vb106 b106 0 0
m107 d107 g107 0 b107 nd4 w=1u l=0.15u
vd107 d107 0 3
vg107 g107 0 1.5
vb107 b107 0 0
m108 d108 g108 0 b108 nd4 w=1u l=0.15u
vd108 d108 0 0.5
vg108 g108 0 1.5
vb108 b108 0 0
m109 d109 g109 0 b109 nd4 w=1u l=0.15u
vd109 d109 0 0.05
vg109 g109 0 1.5
vb109 b109 0 0
m110 d110 g110 0 b110 nd6 w=0.5u l=0.15u
vd110 d110 0 0.5
vg110 g110 0 1.5
vb110 b110 0 0
m111 d111 g111 0 b111 nd6 w=0.5u l=0.15u
vd111 d111 0 0.05
vg111 g111 0 1.5
vb111 b111 0 0
m112 d112 g112 0 b112 nd5 w=10u l=1u
vd112 d112 0 3
vg112 g112 0 1.5
vb112 b112 0 0
m113 d113 g113 0 b113 nd5 w=10u l=1u
vd113 d113 0 0.5
vg113 g113 0 1.5
vb113 b113 0 0
m114 d114 g114 0 b114 nd5 w=10u l=1u
vd114 d114 0 3
vg114 g114 0 1.5
vb114 b114 0 -1.5
.temp 125
.op
* observe: @m1[id] @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[gm] @m1[gds] @m1[gmbs] @m2[id] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[gm] @m2[gds] @m2[gmbs] @m3[id] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[gm] @m3[gds] @m3[gmbs] @m4[id] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[gm] @m4[gds] @m4[gmbs] @m5[id] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[gm] @m5[gds] @m5[gmbs] @m6[id] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[gm] @m6[gds] @m6[gmbs] @m7[id] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[gm] @m7[gds] @m7[gmbs] @m8[id] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[gm] @m8[gds] @m8[gmbs] @m9[id] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[gm] @m9[gds] @m9[gmbs] @m10[id] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[gm] @m10[gds] @m10[gmbs] @m11[id] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[gm] @m11[gds] @m11[gmbs] @m12[id] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[gm] @m12[gds] @m12[gmbs] @m13[id] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[gm] @m13[gds] @m13[gmbs] @m14[id] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[gm] @m14[gds] @m14[gmbs] @m15[id] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[gm] @m15[gds] @m15[gmbs] @m16[id] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[gm] @m16[gds] @m16[gmbs] @m17[id] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[gm] @m17[gds] @m17[gmbs] @m18[id] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[gm] @m18[gds] @m18[gmbs] @m19[id] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[gm] @m19[gds] @m19[gmbs] @m20[id] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[gm] @m20[gds] @m20[gmbs] @m21[id] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[gm] @m21[gds] @m21[gmbs] @m22[id] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[gm] @m22[gds] @m22[gmbs] @m23[id] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[gm] @m23[gds] @m23[gmbs] @m24[id] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[gm] @m24[gds] @m24[gmbs] @m25[id] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[gm] @m25[gds] @m25[gmbs] @m26[id] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[gm] @m26[gds] @m26[gmbs] @m27[id] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[gm] @m27[gds] @m27[gmbs] @m28[id] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[gm] @m28[gds] @m28[gmbs] @m29[id] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[gm] @m29[gds] @m29[gmbs] @m30[id] @m30[vth] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[gm] @m30[gds] @m30[gmbs] @m31[id] @m31[vth] @m31[vgsteff] @m31[vdsat] @m31[vdseff] @m31[gm] @m31[gds] @m31[gmbs] @m32[id] @m32[vth] @m32[vgsteff] @m32[vdsat] @m32[vdseff] @m32[gm] @m32[gds] @m32[gmbs] @m33[id] @m33[vth] @m33[vgsteff] @m33[vdsat] @m33[vdseff] @m33[gm] @m33[gds] @m33[gmbs] @m34[id] @m34[vth] @m34[vgsteff] @m34[vdsat] @m34[vdseff] @m34[gm] @m34[gds] @m34[gmbs] @m35[id] @m35[vth] @m35[vgsteff] @m35[vdsat] @m35[vdseff] @m35[gm] @m35[gds] @m35[gmbs] @m36[id] @m36[vth] @m36[vgsteff] @m36[vdsat] @m36[vdseff] @m36[gm] @m36[gds] @m36[gmbs] @m37[id] @m37[vth] @m37[vgsteff] @m37[vdsat] @m37[vdseff] @m37[gm] @m37[gds] @m37[gmbs] @m38[id] @m38[vth] @m38[vgsteff] @m38[vdsat] @m38[vdseff] @m38[gm] @m38[gds] @m38[gmbs] @m39[id] @m39[vth] @m39[vgsteff] @m39[vdsat] @m39[vdseff] @m39[gm] @m39[gds] @m39[gmbs] @m40[id] @m40[vth] @m40[vgsteff] @m40[vdsat] @m40[vdseff] @m40[gm] @m40[gds] @m40[gmbs] @m41[id] @m41[vth] @m41[vgsteff] @m41[vdsat] @m41[vdseff] @m41[gm] @m41[gds] @m41[gmbs] @m42[id] @m42[vth] @m42[vgsteff] @m42[vdsat] @m42[vdseff] @m42[gm] @m42[gds] @m42[gmbs] @m43[id] @m43[vth] @m43[vgsteff] @m43[vdsat] @m43[vdseff] @m43[gm] @m43[gds] @m43[gmbs] @m44[id] @m44[vth] @m44[vgsteff] @m44[vdsat] @m44[vdseff] @m44[gm] @m44[gds] @m44[gmbs] @m45[id] @m45[vth] @m45[vgsteff] @m45[vdsat] @m45[vdseff] @m45[gm] @m45[gds] @m45[gmbs] @m46[id] @m46[vth] @m46[vgsteff] @m46[vdsat] @m46[vdseff] @m46[gm] @m46[gds] @m46[gmbs] @m47[id] @m47[vth] @m47[vgsteff] @m47[vdsat] @m47[vdseff] @m47[gm] @m47[gds] @m47[gmbs] @m48[id] @m48[vth] @m48[vgsteff] @m48[vdsat] @m48[vdseff] @m48[gm] @m48[gds] @m48[gmbs] @m49[id] @m49[vth] @m49[vgsteff] @m49[vdsat] @m49[vdseff] @m49[gm] @m49[gds] @m49[gmbs] @m50[id] @m50[vth] @m50[vgsteff] @m50[vdsat] @m50[vdseff] @m50[gm] @m50[gds] @m50[gmbs] @m51[id] @m51[vth] @m51[vgsteff] @m51[vdsat] @m51[vdseff] @m51[gm] @m51[gds] @m51[gmbs] @m52[id] @m52[vth] @m52[vgsteff] @m52[vdsat] @m52[vdseff] @m52[gm] @m52[gds] @m52[gmbs] @m53[id] @m53[vth] @m53[vgsteff] @m53[vdsat] @m53[vdseff] @m53[gm] @m53[gds] @m53[gmbs] @m54[id] @m54[vth] @m54[vgsteff] @m54[vdsat] @m54[vdseff] @m54[gm] @m54[gds] @m54[gmbs] @m55[id] @m55[vth] @m55[vgsteff] @m55[vdsat] @m55[vdseff] @m55[gm] @m55[gds] @m55[gmbs] @m56[id] @m56[vth] @m56[vgsteff] @m56[vdsat] @m56[vdseff] @m56[gm] @m56[gds] @m56[gmbs] @m57[id] @m57[vth] @m57[vgsteff] @m57[vdsat] @m57[vdseff] @m57[gm] @m57[gds] @m57[gmbs] @m58[id] @m58[vth] @m58[vgsteff] @m58[vdsat] @m58[vdseff] @m58[gm] @m58[gds] @m58[gmbs] @m59[id] @m59[vth] @m59[vgsteff] @m59[vdsat] @m59[vdseff] @m59[gm] @m59[gds] @m59[gmbs] @m60[id] @m60[vth] @m60[vgsteff] @m60[vdsat] @m60[vdseff] @m60[gm] @m60[gds] @m60[gmbs] @m61[id] @m61[vth] @m61[vgsteff] @m61[vdsat] @m61[vdseff] @m61[gm] @m61[gds] @m61[gmbs] @m62[id] @m62[vth] @m62[vgsteff] @m62[vdsat] @m62[vdseff] @m62[gm] @m62[gds] @m62[gmbs] @m63[id] @m63[vth] @m63[vgsteff] @m63[vdsat] @m63[vdseff] @m63[gm] @m63[gds] @m63[gmbs] @m64[id] @m64[vth] @m64[vgsteff] @m64[vdsat] @m64[vdseff] @m64[gm] @m64[gds] @m64[gmbs] @m65[id] @m65[vth] @m65[vgsteff] @m65[vdsat] @m65[vdseff] @m65[gm] @m65[gds] @m65[gmbs] @m66[id] @m66[vth] @m66[vgsteff] @m66[vdsat] @m66[vdseff] @m66[gm] @m66[gds] @m66[gmbs] @m67[id] @m67[vth] @m67[vgsteff] @m67[vdsat] @m67[vdseff] @m67[gm] @m67[gds] @m67[gmbs] @m68[id] @m68[vth] @m68[vgsteff] @m68[vdsat] @m68[vdseff] @m68[gm] @m68[gds] @m68[gmbs] @m69[id] @m69[vth] @m69[vgsteff] @m69[vdsat] @m69[vdseff] @m69[gm] @m69[gds] @m69[gmbs] @m70[id] @m70[vth] @m70[vgsteff] @m70[vdsat] @m70[vdseff] @m70[gm] @m70[gds] @m70[gmbs] @m71[id] @m71[vth] @m71[vgsteff] @m71[vdsat] @m71[vdseff] @m71[gm] @m71[gds] @m71[gmbs] @m72[id] @m72[vth] @m72[vgsteff] @m72[vdsat] @m72[vdseff] @m72[gm] @m72[gds] @m72[gmbs] @m73[id] @m73[vth] @m73[vgsteff] @m73[vdsat] @m73[vdseff] @m73[gm] @m73[gds] @m73[gmbs] @m74[id] @m74[vth] @m74[vgsteff] @m74[vdsat] @m74[vdseff] @m74[gm] @m74[gds] @m74[gmbs] @m75[id] @m75[vth] @m75[vgsteff] @m75[vdsat] @m75[vdseff] @m75[gm] @m75[gds] @m75[gmbs] @m76[id] @m76[vth] @m76[vgsteff] @m76[vdsat] @m76[vdseff] @m76[gm] @m76[gds] @m76[gmbs] @m77[id] @m77[vth] @m77[vgsteff] @m77[vdsat] @m77[vdseff] @m77[gm] @m77[gds] @m77[gmbs] @m78[id] @m78[vth] @m78[vgsteff] @m78[vdsat] @m78[vdseff] @m78[gm] @m78[gds] @m78[gmbs] @m79[id] @m79[vth] @m79[vgsteff] @m79[vdsat] @m79[vdseff] @m79[gm] @m79[gds] @m79[gmbs] @m80[id] @m80[vth] @m80[vgsteff] @m80[vdsat] @m80[vdseff] @m80[gm] @m80[gds] @m80[gmbs] @m81[id] @m81[vth] @m81[vgsteff] @m81[vdsat] @m81[vdseff] @m81[gm] @m81[gds] @m81[gmbs] @m82[id] @m82[vth] @m82[vgsteff] @m82[vdsat] @m82[vdseff] @m82[gm] @m82[gds] @m82[gmbs] @m83[id] @m83[vth] @m83[vgsteff] @m83[vdsat] @m83[vdseff] @m83[gm] @m83[gds] @m83[gmbs] @m84[id] @m84[vth] @m84[vgsteff] @m84[vdsat] @m84[vdseff] @m84[gm] @m84[gds] @m84[gmbs] @m85[id] @m85[vth] @m85[vgsteff] @m85[vdsat] @m85[vdseff] @m85[gm] @m85[gds] @m85[gmbs] @m86[id] @m86[vth] @m86[vgsteff] @m86[vdsat] @m86[vdseff] @m86[gm] @m86[gds] @m86[gmbs] @m87[id] @m87[vth] @m87[vgsteff] @m87[vdsat] @m87[vdseff] @m87[gm] @m87[gds] @m87[gmbs] @m88[id] @m88[vth] @m88[vgsteff] @m88[vdsat] @m88[vdseff] @m88[gm] @m88[gds] @m88[gmbs] @m89[id] @m89[vth] @m89[vgsteff] @m89[vdsat] @m89[vdseff] @m89[gm] @m89[gds] @m89[gmbs] @m90[id] @m90[vth] @m90[vgsteff] @m90[vdsat] @m90[vdseff] @m90[gm] @m90[gds] @m90[gmbs] @m91[id] @m91[vth] @m91[vgsteff] @m91[vdsat] @m91[vdseff] @m91[gm] @m91[gds] @m91[gmbs] @m92[id] @m92[vth] @m92[vgsteff] @m92[vdsat] @m92[vdseff] @m92[gm] @m92[gds] @m92[gmbs] @m93[id] @m93[vth] @m93[vgsteff] @m93[vdsat] @m93[vdseff] @m93[gm] @m93[gds] @m93[gmbs] @m94[id] @m94[vth] @m94[vgsteff] @m94[vdsat] @m94[vdseff] @m94[gm] @m94[gds] @m94[gmbs] @m95[id] @m95[vth] @m95[vgsteff] @m95[vdsat] @m95[vdseff] @m95[gm] @m95[gds] @m95[gmbs] @m96[id] @m96[vth] @m96[vgsteff] @m96[vdsat] @m96[vdseff] @m96[gm] @m96[gds] @m96[gmbs] @m97[id] @m97[vth] @m97[vgsteff] @m97[vdsat] @m97[vdseff] @m97[gm] @m97[gds] @m97[gmbs] @m98[id] @m98[vth] @m98[vgsteff] @m98[vdsat] @m98[vdseff] @m98[gm] @m98[gds] @m98[gmbs] @m98[isub] @m99[id] @m99[vth] @m99[vgsteff] @m99[vdsat] @m99[vdseff] @m99[gm] @m99[gds] @m99[gmbs] @m99[isub] @m100[id] @m100[vth] @m100[vgsteff] @m100[vdsat] @m100[vdseff] @m100[gm] @m100[gds] @m100[gmbs] @m100[isub] @m101[id] @m101[vth] @m101[vgsteff] @m101[vdsat] @m101[vdseff] @m101[gm] @m101[gds] @m101[gmbs] @m102[id] @m102[vth] @m102[vgsteff] @m102[vdsat] @m102[vdseff] @m102[gm] @m102[gds] @m102[gmbs] @m103[id] @m103[vth] @m103[vgsteff] @m103[vdsat] @m103[vdseff] @m103[gm] @m103[gds] @m103[gmbs] @m104[id] @m104[vth] @m104[vgsteff] @m104[vdsat] @m104[vdseff] @m104[gm] @m104[gds] @m104[gmbs] @m105[id] @m105[vth] @m105[vgsteff] @m105[vdsat] @m105[vdseff] @m105[gm] @m105[gds] @m105[gmbs] @m106[id] @m106[vth] @m106[vgsteff] @m106[vdsat] @m106[vdseff] @m106[gm] @m106[gds] @m106[gmbs] @m107[id] @m107[vth] @m107[vgsteff] @m107[vdsat] @m107[vdseff] @m107[gm] @m107[gds] @m107[gmbs] @m108[id] @m108[vth] @m108[vgsteff] @m108[vdsat] @m108[vdseff] @m108[gm] @m108[gds] @m108[gmbs] @m109[id] @m109[vth] @m109[vgsteff] @m109[vdsat] @m109[vdseff] @m109[gm] @m109[gds] @m109[gmbs] @m110[id] @m110[vth] @m110[vgsteff] @m110[vdsat] @m110[vdseff] @m110[gm] @m110[gds] @m110[gmbs] @m111[id] @m111[vth] @m111[vgsteff] @m111[vdsat] @m111[vdseff] @m111[gm] @m111[gds] @m111[gmbs] @m112[id] @m112[vth] @m112[vgsteff] @m112[vdsat] @m112[vdseff] @m112[gm] @m112[gds] @m112[gmbs] @m113[id] @m113[vth] @m113[vgsteff] @m113[vdsat] @m113[vdseff] @m113[gm] @m113[gds] @m113[gmbs] @m114[id] @m114[vth] @m114[vgsteff] @m114[vdsat] @m114[vdseff] @m114[gm] @m114[gds] @m114[gmbs]
