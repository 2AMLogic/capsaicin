* BSIM4.5.0 drain-induced threshold shift by pocket implant (DITS), the output
* conductance of (5.7.15): `pdits`, `pditsd` and `pditsl`. The oracle forms the Early
* voltage as `F_rout / pdits * (1 + (1 + pditsl Leff) exp(pditsd Vds))`, with the pocket
* factor of (5.7.6) (`fprout`, the thermal voltage at the temperature of evaluation),
* `Leff` in metres and the forward drain bias in volts relative to the operating source;
* `docs/bsim4.md` records the probes. The current takes a third factor
* `1 + (Vds - Vdseff) / Vadits`, before impact ionisation. `Vdsat` and `Vdseff` do not
* move. At `pdits = 0` the term is off. A negative `pdits` or `pditsl` is fatal in the
* oracle and is refused here (`aborted/`); a negative `pditsd` is accepted. Held at three
* gate biases and in the linear region, with the drain, length and pocket factors, with
* the gate-dependent series resistance, with `pvag`, with DIBL, with impact ionisation,
* with SCBE, with the geometry terms of `pdits` and `pditsd`, on a checked card, with the
* source-end velocity limit, at reverse body bias, in reverse operation, on fingers, at a
* narrow width, with parallel multiplicity and on p-channel cards at mirrored biases.
.model plain nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 
.model dits nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 pdits=1
.model drain nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 pdits=1 pditsd=1
.model falling nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 pdits=1 pditsd=-1
.model fast nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 pdits=1 pditsd=5
.model length nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 pdits=1 pditsl=1e6
.model pocket nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 pdits=1 fprout=1e5
.model gate nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 pdits=1 rdsw=200 prwg=0.5
.model pvag nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 pdits=1 vsat=8e4 rdsw=200 pvag=3
.model dibl nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 pdits=1 pdiblc1=0.39 pdiblc2=0.0086
.model impact nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 pdits=1 alpha0=1e-7 beta0=30
.model scbe nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 pdits=1 pscbe2=1e-3
.model geom nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 pdits=1 lpdits=1e6 wpdits=1e6 ppdits=1e6 lpditsd=0.5
.model checked nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 pdits=1 paramchk=1
.model velocity nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 pdits=1 vtl=2e4
.model control nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 vtl=2e4
.model p_dits pmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 vth0=-0.3 pdits=1
.model p_drain pmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 vth0=-0.3 pdits=1 pditsd=1
.model p_plain pmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 vth0=-0.3 
m0 d0 g0 0 0 plain w=10u l=1u
vd0 d0 0 3.0
vg0 g0 0 1.5
m1 d1 g1 0 0 dits w=10u l=1u
vd1 d1 0 3.0
vg1 g1 0 1.5
m2 d2 g2 0 0 dits w=10u l=1u
vd2 d2 0 3.0
vg2 g2 0 0.6
m3 d3 g3 0 0 dits w=10u l=1u
vd3 d3 0 3.0
vg3 g3 0 0.25
m4 d4 g4 0 0 dits w=10u l=1u
vd4 d4 0 0.1
vg4 g4 0 0.8
m5 d5 g5 0 0 dits w=10u l=1u
vd5 d5 0 0.0
vg5 g5 0 1.5
m6 d6 g6 0 0 drain w=10u l=1u
vd6 d6 0 3.0
vg6 g6 0 1.5
m7 d7 g7 0 0 drain w=10u l=1u
vd7 d7 0 1.0
vg7 g7 0 1.5
m8 d8 g8 0 0 falling w=10u l=1u
vd8 d8 0 3.0
vg8 g8 0 1.5
m9 d9 g9 0 0 fast w=10u l=1u
vd9 d9 0 3.0
vg9 g9 0 1.5
m10 d10 g10 0 0 fast w=10u l=1u
vd10 d10 0 0.5
vg10 g10 0 1.5
m11 d11 g11 0 0 length w=10u l=0.1u
vd11 d11 0 3.0
vg11 g11 0 1.5
m12 d12 g12 0 0 length w=10u l=1u
vd12 d12 0 3.0
vg12 g12 0 1.5
m13 d13 g13 0 0 length w=10u l=10u
vd13 d13 0 3.0
vg13 g13 0 1.5
m14 d14 g14 0 0 pocket w=10u l=1u
vd14 d14 0 3.0
vg14 g14 0 1.5
m15 d15 g15 0 0 pocket w=10u l=1u
vd15 d15 0 3.0
vg15 g15 0 0.25
m16 d16 g16 0 0 gate w=10u l=1u
vd16 d16 0 3.0
vg16 g16 0 1.5
m17 d17 g17 0 0 pvag w=10u l=1u
vd17 d17 0 1.2
vg17 g17 0 1.0
m18 d18 g18 0 0 dibl w=10u l=1u
vd18 d18 0 3.0
vg18 g18 0 1.5
m19 d19 g19 0 0 dibl w=10u l=0.15u
vd19 d19 0 3.0
vg19 g19 0 1.5
m20 d20 g20 0 0 impact w=10u l=0.15u
vd20 d20 0 5.0
vg20 g20 0 1.5
m21 d21 g21 0 0 impact w=10u l=0.15u
vd21 d21 0 3.0
vg21 g21 0 1.5
m22 d22 g22 0 0 scbe w=10u l=1u
vd22 d22 0 5.0
vg22 g22 0 1.5
m23 d23 g23 0 0 geom w=10u l=0.5u
vd23 d23 0 3.0
vg23 g23 0 1.5
m24 d24 g24 0 0 geom w=2u l=2u
vd24 d24 0 3.0
vg24 g24 0 1.5
m25 d25 g25 0 0 checked w=10u l=1u
vd25 d25 0 3.0
vg25 g25 0 1.5
m26 d26 g26 0 b26 dits w=10u l=1u
vd26 d26 0 3.0
vg26 g26 0 1.5
vb26 b26 0 -1.5
m27 d27 g27 0 0 dits w=10u l=1u
vd27 d27 0 -3.0
vg27 g27 0 1.5
m28 d28 g28 0 0 dits w=10u l=1u
vd28 d28 0 -3.0
vg28 g28 0 -1.5
m29 d29 g29 0 0 dits w=10u l=1u nf=4
vd29 d29 0 3.0
vg29 g29 0 1.5
m30 d30 g30 0 0 dits w=1u l=1u
vd30 d30 0 3.0
vg30 g30 0 1.5
m31 d31 g31 0 0 dits w=10u l=1u m=2
vd31 d31 0 3.0
vg31 g31 0 1.5
m32 d32 g32 0 0 p_dits w=10u l=1u
vd32 d32 0 -3.0
vg32 g32 0 -1.5
m33 d33 g33 0 0 p_drain w=10u l=1u
vd33 d33 0 -3.0
vg33 g33 0 -1.5
m34 d34 g34 0 0 p_plain w=10u l=1u
vd34 d34 0 -3.0
vg34 g34 0 -1.5
m35 d35 g35 0 0 p_dits w=10u l=1u
vd35 d35 0 -1.0
vg35 g35 0 -1.5
m36 d36 g36 0 0 p_dits w=10u l=1u
vd36 d36 0 3.0
vg36 g36 0 1.5
m37 d37 g37 0 0 velocity w=10u l=1u
vd37 d37 0 3.0
vg37 g37 0 1.5
m38 d38 g38 0 0 control w=10u l=1u
vd38 d38 0 3.0
vg38 g38 0 1.5
* m39 and m40 put the DITS exponent at 600 and 720, either side of the
* overflow of the exponential.
.model steep nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 pdits=1 pditsd=200
m39 d39 g39 0 0 steep w=10u l=1u
vd39 d39 0 3.0
vg39 g39 0 1.5
.model overflow nmos level=54 version=4.5 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0.01 pscbe1=1e8 pscbe2=0 paramchk=0 vth0=0.3 pclm=0.5 vsat=2e7 pdits=1 pditsd=240
m40 d40 g40 0 0 overflow w=10u l=1u
vd40 d40 0 3.0
vg40 g40 0 1.5
* m41 to m48 put the exponent at 33.9, 34.02, 36 and -36 (gated negative
* resistance) and 33.9, 34.02, 36 and 720 (positive, delta 0): above 34 the
* oracle holds the exponential and drops its slope.
.model gated0 nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-8 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=1e-10 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=-1 rdswmin=0 paramchk=0 prwg=1 pdits=10 pditsd=11.3
m41 d41 g41 0 0 gated0 w=10u l=1u
vd41 d41 0 3.0
vg41 g41 0 1.5
.model gated1 nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-8 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=1e-10 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=-1 rdswmin=0 paramchk=0 prwg=1 pdits=10 pditsd=11.34
m42 d42 g42 0 0 gated1 w=10u l=1u
vd42 d42 0 3.0
vg42 g42 0 1.5
.model gated2 nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-8 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=1e-10 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=-1 rdswmin=0 paramchk=0 prwg=1 pdits=10 pditsd=12
m43 d43 g43 0 0 gated2 w=10u l=1u
vd43 d43 0 3.0
vg43 g43 0 1.5
.model gated3 nmos vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-8 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=1e-10 pscbe1=1e8 pscbe2=0 level=54 version=4.5 vsat=8e4 rdsw=-1 rdswmin=0 paramchk=0 prwg=1 pdits=10 pditsd=-12
m44 d44 g44 0 0 gated3 w=10u l=1u
vd44 d44 0 3.0
vg44 g44 0 1.5
.model flat0 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0 vsat=8e4 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 prwg=0 rdswmin=100 pdits=1000 pditsd=11.3
m45 d45 g45 0 0 flat0 w=10u l=1u
vd45 d45 0 3.0
vg45 g45 0 1.5
.model flat1 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0 vsat=8e4 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 prwg=0 rdswmin=100 pdits=1000 pditsd=11.34
m46 d46 g46 0 0 flat1 w=10u l=1u
vd46 d46 0 3.0
vg46 g46 0 1.5
.model flat2 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0 vsat=8e4 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 prwg=0 rdswmin=100 pdits=1000 pditsd=12
m47 d47 g47 0 0 flat2 w=10u l=1u
vd47 d47 0 3.0
vg47 g47 0 1.5
.model flat3 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rsh=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 alpha0=0 a1=0 a2=1 delta=0 vsat=8e4 pscbe1=1e8 pscbe2=0 paramchk=0 rdsw=200 prwg=0 rdswmin=100 pdits=1000 pditsd=240
m48 d48 g48 0 0 flat3 w=10u l=1u
vd48 d48 0 3.0
vg48 g48 0 1.5
.temp 27
.op
* observe: @m0[vth] @m0[vgsteff] @m0[vdsat] @m0[vdseff] @m0[id] @m0[isub] @m0[gm] @m0[gds] @m0[gmbs] @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[id] @m1[isub] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[id] @m2[isub] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[id] @m3[isub] @m3[gm] @m3[gds] @m3[gmbs] @m4[vth] @m4[vgsteff] @m4[vdsat] @m4[vdseff] @m4[id] @m4[isub] @m4[gm] @m4[gds] @m4[gmbs] @m5[vth] @m5[vgsteff] @m5[vdsat] @m5[vdseff] @m5[id] @m5[isub] @m5[gm] @m5[gds] @m5[gmbs] @m6[vth] @m6[vgsteff] @m6[vdsat] @m6[vdseff] @m6[id] @m6[isub] @m6[gm] @m6[gds] @m6[gmbs] @m7[vth] @m7[vgsteff] @m7[vdsat] @m7[vdseff] @m7[id] @m7[isub] @m7[gm] @m7[gds] @m7[gmbs] @m8[vth] @m8[vgsteff] @m8[vdsat] @m8[vdseff] @m8[id] @m8[isub] @m8[gm] @m8[gds] @m8[gmbs] @m9[vth] @m9[vgsteff] @m9[vdsat] @m9[vdseff] @m9[id] @m9[isub] @m9[gm] @m9[gds] @m9[gmbs] @m10[vth] @m10[vgsteff] @m10[vdsat] @m10[vdseff] @m10[id] @m10[isub] @m10[gm] @m10[gds] @m10[gmbs] @m11[vth] @m11[vgsteff] @m11[vdsat] @m11[vdseff] @m11[id] @m11[isub] @m11[gm] @m11[gds] @m11[gmbs] @m12[vth] @m12[vgsteff] @m12[vdsat] @m12[vdseff] @m12[id] @m12[isub] @m12[gm] @m12[gds] @m12[gmbs] @m13[vth] @m13[vgsteff] @m13[vdsat] @m13[vdseff] @m13[id] @m13[isub] @m13[gm] @m13[gds] @m13[gmbs] @m14[vth] @m14[vgsteff] @m14[vdsat] @m14[vdseff] @m14[id] @m14[isub] @m14[gm] @m14[gds] @m14[gmbs] @m15[vth] @m15[vgsteff] @m15[vdsat] @m15[vdseff] @m15[id] @m15[isub] @m15[gm] @m15[gds] @m15[gmbs] @m16[vth] @m16[vgsteff] @m16[vdsat] @m16[vdseff] @m16[id] @m16[isub] @m16[gm] @m16[gds] @m16[gmbs] @m17[vth] @m17[vgsteff] @m17[vdsat] @m17[vdseff] @m17[id] @m17[isub] @m17[gm] @m17[gds] @m17[gmbs] @m18[vth] @m18[vgsteff] @m18[vdsat] @m18[vdseff] @m18[id] @m18[isub] @m18[gm] @m18[gds] @m18[gmbs] @m19[vth] @m19[vgsteff] @m19[vdsat] @m19[vdseff] @m19[id] @m19[isub] @m19[gm] @m19[gds] @m19[gmbs] @m20[vth] @m20[vgsteff] @m20[vdsat] @m20[vdseff] @m20[id] @m20[isub] @m20[gm] @m20[gds] @m20[gmbs] @m21[vth] @m21[vgsteff] @m21[vdsat] @m21[vdseff] @m21[id] @m21[isub] @m21[gm] @m21[gds] @m21[gmbs] @m22[vth] @m22[vgsteff] @m22[vdsat] @m22[vdseff] @m22[id] @m22[isub] @m22[gm] @m22[gds] @m22[gmbs] @m23[vth] @m23[vgsteff] @m23[vdsat] @m23[vdseff] @m23[id] @m23[isub] @m23[gm] @m23[gds] @m23[gmbs] @m24[vth] @m24[vgsteff] @m24[vdsat] @m24[vdseff] @m24[id] @m24[isub] @m24[gm] @m24[gds] @m24[gmbs] @m25[vth] @m25[vgsteff] @m25[vdsat] @m25[vdseff] @m25[id] @m25[isub] @m25[gm] @m25[gds] @m25[gmbs] @m26[vth] @m26[vgsteff] @m26[vdsat] @m26[vdseff] @m26[id] @m26[isub] @m26[gm] @m26[gds] @m26[gmbs] @m27[vth] @m27[vgsteff] @m27[vdsat] @m27[vdseff] @m27[id] @m27[isub] @m27[gm] @m27[gds] @m27[gmbs] @m28[vth] @m28[vgsteff] @m28[vdsat] @m28[vdseff] @m28[id] @m28[isub] @m28[gm] @m28[gds] @m28[gmbs] @m29[vth] @m29[vgsteff] @m29[vdsat] @m29[vdseff] @m29[id] @m29[isub] @m29[gm] @m29[gds] @m29[gmbs] @m30[vth] @m30[vgsteff] @m30[vdsat] @m30[vdseff] @m30[id] @m30[isub] @m30[gm] @m30[gds] @m30[gmbs] @m31[vth] @m31[vgsteff] @m31[vdsat] @m31[vdseff] @m31[id] @m31[isub] @m31[gm] @m31[gds] @m31[gmbs] @m32[vth] @m32[vgsteff] @m32[vdsat] @m32[vdseff] @m32[id] @m32[isub] @m32[gm] @m32[gds] @m32[gmbs] @m33[vth] @m33[vgsteff] @m33[vdsat] @m33[vdseff] @m33[id] @m33[isub] @m33[gm] @m33[gds] @m33[gmbs] @m34[vth] @m34[vgsteff] @m34[vdsat] @m34[vdseff] @m34[id] @m34[isub] @m34[gm] @m34[gds] @m34[gmbs] @m35[vth] @m35[vgsteff] @m35[vdsat] @m35[vdseff] @m35[id] @m35[isub] @m35[gm] @m35[gds] @m35[gmbs] @m36[vth] @m36[vgsteff] @m36[vdsat] @m36[vdseff] @m36[id] @m36[isub] @m36[gm] @m36[gds] @m36[gmbs] @m37[vth] @m37[vgsteff] @m37[vdsat] @m37[vdseff] @m37[id] @m37[isub] @m37[gm] @m37[gds] @m37[gmbs] @m38[vth] @m38[vgsteff] @m38[vdsat] @m38[vdseff] @m38[id] @m38[isub] @m38[gm] @m38[gds] @m38[gmbs] @m39[id] @m39[gm] @m39[gds] @m39[gmbs] @m39[vdsat] @m40[id] @m40[gm] @m40[gds] @m40[gmbs] @m40[vdsat] @m41[vth] @m41[vgsteff] @m41[vdsat] @m41[vdseff] @m41[id] @m41[isub] @m41[gm] @m41[gds] @m41[gmbs] @m42[vth] @m42[vgsteff] @m42[vdsat] @m42[vdseff] @m42[id] @m42[isub] @m42[gm] @m42[gds] @m42[gmbs] @m43[vth] @m43[vgsteff] @m43[vdsat] @m43[vdseff] @m43[id] @m43[isub] @m43[gm] @m43[gds] @m43[gmbs] @m44[vth] @m44[vgsteff] @m44[vdsat] @m44[vdseff] @m44[id] @m44[isub] @m44[gm] @m44[gds] @m44[gmbs] @m45[vth] @m45[vgsteff] @m45[vdsat] @m45[vdseff] @m45[id] @m45[isub] @m45[gm] @m45[gds] @m45[gmbs] @m46[vth] @m46[vgsteff] @m46[vdsat] @m46[vdseff] @m46[id] @m46[isub] @m46[gm] @m46[gds] @m46[gmbs] @m47[vth] @m47[vgsteff] @m47[vdsat] @m47[vdseff] @m47[id] @m47[isub] @m47[gm] @m47[gds] @m47[gmbs] @m48[vth] @m48[vgsteff] @m48[vdsat] @m48[vdseff] @m48[id] @m48[isub] @m48[gm] @m48[gds] @m48[gmbs]
.end
