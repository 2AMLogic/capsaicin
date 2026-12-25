* BSIM4.5.0 threshold voltage on degenerate cards: the oracle solves the operating point and
* prints numbers no model holds, at Vds = Vgs = 1.5 V, Vbs = 0 V, on one 1 um x 0.15 um device.
* The cards are those of ../threshold_terms.sp. The DC core refuses each card at its three
* entry points.
* - dsub = 0 (m1) and drout = 0 with dsub omitted (m2): the DIBL length factor of (2.4.11) is
*   singular. ngspice-47 prints @m1[vth] = @m2[vth] = -3.50077045627180e+13 V,
*   @m1[id] = 1.578226390096589e-14 A and @m1[vdsat] = 3.295263106021767e+13 V; with dsub = 0
*   on the `base` card of ../current_terms.sp, a 10 um x 1 um device at Vds = 2 V, it prints
*   -3.88974495138314e+10 V, 2.680970356252999e+08 A and a drain saturation voltage of 1000 V.
*   A negative dsub or drout is fatal instead (../aborted/dsub_negative.sp,
*   ../aborted/drout_negative.sp).
* - toxp = 4e-9 without toxe (m3), and dtox = 5e-10 without toxe and toxp (m4): the oracle
*   takes the electrical thickness from its own defaults. ngspice-47 prints @m3[vth] =
*   3.830505858943680e-01 V and @m3[id] = 5.201484109423053e-04 A; @m4[vth] =
*   2.999953210775183e-01 V and @m4[id] = 6.925028628598787e-04 A. With toxm given as on
*   the `base` card of ../current_terms.sp, at 10 um x 1 um and Vds = 2 V, m3's card prints
*   3.000000000000831e+11 V and m4's the values of toxe = 4e-9.
* reltol: 2e-4
.temp 27
.model dsub0 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 dsub=0
.model drout0 nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0.08 dvt2=0 keta=0 drout=0
.model notoxe nmos level=54 version=4.5 vth0=0.3 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
.model dtox nmos level=54 version=4.5 vth0=0.3 dtox=5e-10 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 dvt0=0 eta0=0 dvt2=0 keta=0
m1 d g 0 0 dsub0 w=1u l=0.15u
m2 d g 0 0 drout0 w=1u l=0.15u
m3 d g 0 0 notoxe w=1u l=0.15u
m4 d g 0 0 dtox w=1u l=0.15u
vd d 0 1.5
vg g 0 1.5
.control
set numdgt=15
op
print @m1[vth] @m1[id] @m1[vdsat] @m2[vth] @m3[vth] @m3[id] @m4[vth] @m4[id]
quit
.endc
.end
