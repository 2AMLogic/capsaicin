* The pinned sky130 `nfet_g5v0d16v0` card at the `tt` corner and 27 C: the first pinned card
* with `rdsmod = 1` (docs/bsim4.md, the external source/drain resistance). The card puts `rdw`
* between the drain and the intrinsic device and takes `rdsw` out of the current; its `rsh`
* reaches the terminals only through the squares, which the wrapper defaults to zero, so the
* oracle falls back to its 1000 S contact conductance there (`Warning: Drain conductance reset
* to 1.0e3 mho`). The MOSFET inside the wrapper is `msky130_fd_pr__nfet_g5v0d16v0__base`. The
* card is binned to 0.7 um and 2.2 um lengths and to 5, 20 and 50 um widths, and the wrapper
* defaults (`w = l = 1 um`) lie in no bin, so every instance gives its size. Linear and
* saturation bias, reverse and forward body bias, the off state, subthreshold, the five bins,
* fingers, the stress distances (the card's stress effect is on), reverse operation, and
* diffusion squares in series with the external resistances, and the drain bias taken to 16 V:
* with `alpha0 = 3e-5` and `beta0 = 75` the substrate current is 62 uA at 10 V, 1.4 mA at 12 V,
* 20 mA at 15 V and 41 mA at 16 V, and the card's body-resistance network lifts the intrinsic
* body by 25 Ohm times it, 1.5 mV to 1.03 V (docs/bsim4.md), which the DC core models. `x22` to
* `x24` take the 20 um device to 12, 14 and 15 V at `Vgs = 10 V`, `x25` and `x26` to 12 V and
* 14 V at `Vgs = 5 V`, and `x27` to 16 V at `Vgs = 10 V`: there the oracle's body-source
* junction, at its node between the intrinsic body and the external bulk node, carries 1.1 uA
* and moves the body by about 1e-5 V, within the guard (docs/bsim4.md, the substrate-resistance
* network). Channel current and conductances use the docs/models.md tolerance and floors.
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp 27
x22 d22 g22 0 b22 sky130_fd_pr__nfet_g5v0d16v0__base w=20 l=0.7
vd22 d22 0 12
vg22 g22 0 10
vb22 b22 0 0
x23 d23 g23 0 b23 sky130_fd_pr__nfet_g5v0d16v0__base w=20 l=0.7
vd23 d23 0 14
vg23 g23 0 10
vb23 b23 0 0
x24 d24 g24 0 b24 sky130_fd_pr__nfet_g5v0d16v0__base w=20 l=0.7
vd24 d24 0 15
vg24 g24 0 10
vb24 b24 0 0
x25 d25 g25 0 b25 sky130_fd_pr__nfet_g5v0d16v0__base w=20 l=0.7
vd25 d25 0 12
vg25 g25 0 5
vb25 b25 0 0
x26 d26 g26 0 b26 sky130_fd_pr__nfet_g5v0d16v0__base w=20 l=0.7
vd26 d26 0 14
vg26 g26 0 5
vb26 b26 0 0
x27 d27 g27 0 b27 sky130_fd_pr__nfet_g5v0d16v0__base w=20 l=0.7
vd27 d27 0 16
vg27 g27 0 10
vb27 b27 0 0
* observe: @m.x1.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x1.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x1.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x1.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x1.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x1.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x1.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x1.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x1.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x2.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x2.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x2.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x2.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x2.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x2.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x2.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x2.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x2.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x3.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x3.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x3.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x3.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x3.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x3.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x3.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x3.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x3.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x4.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x4.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x4.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x4.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x4.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x4.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x4.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x4.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x4.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x5.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x5.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x5.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x5.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x5.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x5.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x5.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x5.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x5.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x6.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x6.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x6.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x6.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x6.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x6.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x6.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x6.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x6.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x7.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x7.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x7.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x7.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x7.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x7.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x7.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x7.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x7.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x8.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x8.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x8.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x8.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x8.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x8.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x8.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x8.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x8.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x9.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x9.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x9.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x9.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x9.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x9.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x9.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x9.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x9.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x10.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x10.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x10.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x10.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x10.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x10.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x10.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x10.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x10.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x11.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x11.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x11.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x11.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x11.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x11.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x11.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x11.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x11.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x12.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x12.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x12.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x12.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x12.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x12.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x12.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x12.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x12.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x13.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x13.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x13.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x13.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x13.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x13.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x13.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x13.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x13.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x14.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x14.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x14.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x14.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x14.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x14.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x14.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x14.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x14.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x15.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x15.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x15.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x15.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x15.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x15.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x15.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x15.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x15.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x16.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x16.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x16.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x16.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x16.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x16.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x16.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x16.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x16.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x17.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x17.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x17.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x17.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x17.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x17.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x17.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x17.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x17.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x18.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x18.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x18.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x18.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x18.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x18.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x18.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x18.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x18.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x19.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x19.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x19.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x19.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x19.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x19.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x19.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x19.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x19.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x20.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x20.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x20.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x20.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x20.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x20.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x20.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x20.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x20.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x21.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x21.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x21.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x21.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x21.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x21.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x21.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x21.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x21.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x22.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x22.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x22.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x22.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x22.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x22.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x22.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x22.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x22.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x23.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x23.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x23.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x23.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x23.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x23.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x23.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x23.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x23.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x24.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x24.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x24.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x24.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x24.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x24.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x24.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x24.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x24.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x25.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x25.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x25.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x25.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x25.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x25.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x25.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x25.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x25.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x26.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x26.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x26.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x26.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x26.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x26.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x26.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x26.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x26.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs] @m.x27.msky130_fd_pr__nfet_g5v0d16v0__base[vth] @m.x27.msky130_fd_pr__nfet_g5v0d16v0__base[vgsteff] @m.x27.msky130_fd_pr__nfet_g5v0d16v0__base[vdsat] @m.x27.msky130_fd_pr__nfet_g5v0d16v0__base[vdseff] @m.x27.msky130_fd_pr__nfet_g5v0d16v0__base[isub] @m.x27.msky130_fd_pr__nfet_g5v0d16v0__base[id] @m.x27.msky130_fd_pr__nfet_g5v0d16v0__base[gm] @m.x27.msky130_fd_pr__nfet_g5v0d16v0__base[gds] @m.x27.msky130_fd_pr__nfet_g5v0d16v0__base[gmbs]
* reltol: 1e-3
x1 d1 g1 0 b1 sky130_fd_pr__nfet_g5v0d16v0__base w=20 l=0.7
vd1 d1 0 0.5
vg1 g1 0 10
vb1 b1 0 0
x2 d2 g2 0 b2 sky130_fd_pr__nfet_g5v0d16v0__base w=20 l=0.7
vd2 d2 0 10
vg2 g2 0 10
vb2 b2 0 0
x3 d3 g3 0 b3 sky130_fd_pr__nfet_g5v0d16v0__base w=20 l=0.7
vd3 d3 0 10
vg3 g3 0 5
vb3 b3 0 0
x4 d4 g4 0 b4 sky130_fd_pr__nfet_g5v0d16v0__base w=20 l=0.7
vd4 d4 0 0.5
vg4 g4 0 5
vb4 b4 0 0
x5 d5 g5 0 b5 sky130_fd_pr__nfet_g5v0d16v0__base w=20 l=0.7
vd5 d5 0 10
vg5 g5 0 10
vb5 b5 0 -5
x6 d6 g6 0 b6 sky130_fd_pr__nfet_g5v0d16v0__base w=20 l=0.7
vd6 d6 0 0.5
vg6 g6 0 10
vb6 b6 0 -5
x7 d7 g7 0 b7 sky130_fd_pr__nfet_g5v0d16v0__base w=20 l=0.7
vd7 d7 0 4
vg7 g7 0 10
vb7 b7 0 0.5
x8 d8 g8 0 b8 sky130_fd_pr__nfet_g5v0d16v0__base w=20 l=0.7
vd8 d8 0 10
vg8 g8 0 0
vb8 b8 0 0
x9 d9 g9 0 b9 sky130_fd_pr__nfet_g5v0d16v0__base w=20 l=0.7
vd9 d9 0 10
vg9 g9 0 2.5
vb9 b9 0 0
x10 d10 g10 0 b10 sky130_fd_pr__nfet_g5v0d16v0__base w=5 l=0.7
vd10 d10 0 10
vg10 g10 0 10
vb10 b10 0 0
x11 d11 g11 0 b11 sky130_fd_pr__nfet_g5v0d16v0__base w=50 l=0.7
vd11 d11 0 10
vg11 g11 0 10
vb11 b11 0 0
x12 d12 g12 0 b12 sky130_fd_pr__nfet_g5v0d16v0__base w=20 l=2.2
vd12 d12 0 10
vg12 g12 0 10
vb12 b12 0 0
x13 d13 g13 0 b13 sky130_fd_pr__nfet_g5v0d16v0__base w=5 l=2.2
vd13 d13 0 0.5
vg13 g13 0 10
vb13 b13 0 0
x14 d14 g14 0 b14 sky130_fd_pr__nfet_g5v0d16v0__base w=5 l=0.7
vd14 d14 0 0.5
vg14 g14 0 10
vb14 b14 0 0
x15 d15 g15 0 b15 sky130_fd_pr__nfet_g5v0d16v0__base w=50 l=0.7
vd15 d15 0 0.5
vg15 g15 0 10
vb15 b15 0 0
x16 d16 g16 0 b16 sky130_fd_pr__nfet_g5v0d16v0__base w=20 l=0.7 nf=2
vd16 d16 0 10
vg16 g16 0 10
vb16 b16 0 0
x17 d17 g17 0 b17 sky130_fd_pr__nfet_g5v0d16v0__base w=20 l=0.7 nf=4
vd17 d17 0 0.5
vg17 g17 0 10
vb17 b17 0 0
x18 d18 g18 0 b18 sky130_fd_pr__nfet_g5v0d16v0__base w=20 l=0.7 sa=0.3 sb=0.6
vd18 d18 0 10
vg18 g18 0 10
vb18 b18 0 0
x19 d19 g19 0 b19 sky130_fd_pr__nfet_g5v0d16v0__base w=20 l=0.7
vd19 d19 0 -0.5
vg19 g19 0 10
vb19 b19 0 0
x20 d20 g20 0 b20 sky130_fd_pr__nfet_g5v0d16v0__base w=20 l=0.7 nrd=2 nrs=1
vd20 d20 0 10
vg20 g20 0 10
vb20 b20 0 0
x21 d21 g21 0 b21 sky130_fd_pr__nfet_g5v0d16v0__base w=20 l=0.7 nrd=2 nrs=1
vd21 d21 0 0.5
vg21 g21 0 10
vb21 b21 0 0
.op
.end
