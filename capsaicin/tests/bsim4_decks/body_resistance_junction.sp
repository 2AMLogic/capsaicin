* BSIM4 junction diode behind the substrate-resistance network: the emission coefficient of
* each junction (8.3.2, 10.1). In the oracle's 4.5.0 path a junction with a written zero area
* conducts `1e-14 exp(V / (n Vt))` per device, and a card that leaves `njd` unwritten gives its
* drain junction the emission coefficient of its source junction, `njs`; a written `njd` is
* honoured (docs/bsim4.md, the substrate-resistance network). The core does not model the
* current, but the guard of its body junctions estimates the drop of each junction with its own
* coefficient: with the manual's default of 1 for an unwritten `njd` it judged a forward-biased
* drain junction on the sky130 cards too strong, 4 times at `njs = 1.0773` and 172 times at
* `njs = 1.3632`, both at 0.5 V and 27 C, and refused it. The card is the `net` card of
* body_resistance.sp on a network of 500 Ohm, with
* `njs = 1.3632` and the junction areas written as zero, so that the diode conducts. m1
* forward-biases the source junction by 0.5 V with the channel off. m2 forward-biases the drain
* junction by 0.5 V with the channel off: the gate sits a volt below the drain terminal, which
* is then the operating source. m3 takes the drain junction to 0.5 V in reverse operation with
* the channel on, the bias at which the guard refused the reverse call of a pair of sky130
* `rf_pfet_01v8_lvt` at a forward body bias that the forward call passes. `Vth`, `Vgsteff`,
* `Vdsat`, `Vdseff`, `isub`, the current and the three conductances are held. With `njd = 1`
* written the same card is refused: the oracle's drain junction then carries 173 times the
* current, which a unit test in dc.rs holds.
* reltol: 2e-4
.model net nmos level=54 version=4.5 vth0=0.3 toxe=4e-9 toxm=4e-9 toxp=4e-9 u0=0.04 k1=0.275 k2=0 lpe0=0 k3=0 eta0=0 etab=0 dvt0=0 dvt0w=0 ua=0 ub=0 uc=0 ud=0 up=0 rdsw=0 rdswmin=0 rsh=0 prwg=0 prwb=0 a0=1 ags=0 b0=0 b1=0 keta=0 pclm=1e-6 pdiblc1=0 pdiblc2=0 a1=0 a2=1 delta=0.01 vsat=2e7 pscbe1=1e8 pscbe2=0 paramchk=0 alpha0=1e-6 beta0=10 rbodymod=1 rbpb=500 rbps=500 rbpd=500 rbsb=1e5 rbdb=1e5 njs=1.3632
m1 d1 g1 0 b1 net w=10u l=1u ad=0 as=0 pd=0 ps=0
vd1 d1 0 0.1
vg1 g1 0 0.0
vb1 b1 0 0.5
m2 d2 g2 0 b2 net w=10u l=1u ad=0 as=0 pd=0 ps=0
vd2 d2 0 -0.5
vg2 g2 0 -1.5
vb2 b2 0 0.0
m3 d3 g3 0 b3 net w=10u l=1u ad=0 as=0 pd=0 ps=0
vd3 d3 0 -0.9
vg3 g3 0 0.9
vb3 b3 0 -0.4
.temp 27
* observe: @m1[vth] @m1[vgsteff] @m1[vdsat] @m1[vdseff] @m1[isub] @m1[id] @m1[gm] @m1[gds] @m1[gmbs] @m2[vth] @m2[vgsteff] @m2[vdsat] @m2[vdseff] @m2[isub] @m2[id] @m2[gm] @m2[gds] @m2[gmbs] @m3[vth] @m3[vgsteff] @m3[vdsat] @m3[vdseff] @m3[isub] @m3[id] @m3[gm] @m3[gds] @m3[gmbs]
.op
.end
