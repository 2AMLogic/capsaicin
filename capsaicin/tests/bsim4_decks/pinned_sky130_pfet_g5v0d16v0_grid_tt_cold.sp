* The pinned sky130 `pfet_g5v0d16v0` device at the `tt` corner and -40 C: the default
* grid of docs/models.md at the default geometry of the `device-oracle` catalogue,
* 5 um by 0.66 um. The grid follows the nominal supply of the device, 5 V, and its
* polarity: the gate in 13 steps from 0 V to the supply, the drain in
* 4 steps from a quarter of the supply to the supply; the step of 0 V is left out, since
* behind the resistance the oracle's drain is a node its solve converges, and there
* `vdseff`, `id` and `gm` are that solve's residual, not a model value; the body takes
* 3 steps from 0 V to the reverse bias of the supply; the body outermost, then the drain, then the gate;
* 156 instances.
* The wrapper `sky130_fd_pr__pfet_g5v0d16v0` puts a drift resistor, a constant at a temperature that
* reads the width of the call, on the drain of its core `sky130_fd_pr__pfet_g5v0d16v0__base`, and two junction
* diodes; the diode at the core's drain node, `dnw2`, is left out, and the one at
* the drain port carries no current to the core. The model-card reader follows the
* resistor and the comparison solves the biases of the core behind it. The wrapper
* passes its own stress distances to the core, `sa = 0.28` and the fixed `sb`.
* The model-card reader (`capsaicin-modelcard`) selects the corner section and the bin
* and evaluates the bin's expressions and geometry terms.
* The nine quantities use the docs/models.md tolerance and floors. The deck needs
* `CAPSAICIN_PDK_SKY130` and is skipped without it.
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
* open diode: sky130_fd_pr__pfet_g5v0d16v0 dnw2
.temp -40
* observe: @m.x1.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x1.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x1.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x1.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x1.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x1.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x1.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x1.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x1.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x2.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x2.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x2.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x2.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x2.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x2.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x2.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x2.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x2.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x3.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x3.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x3.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x3.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x3.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x3.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x3.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x3.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x3.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x4.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x4.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x4.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x4.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x4.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x4.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x4.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x4.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x4.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x5.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x5.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x5.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x5.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x5.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x5.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x5.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x5.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x5.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x6.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x6.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x6.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x6.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x6.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x6.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x6.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x6.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x6.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x7.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x7.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x7.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x7.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x7.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x7.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x7.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x7.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x7.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x8.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x8.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x8.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x8.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x8.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x8.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x8.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x8.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x8.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x9.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x9.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x9.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x9.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x9.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x9.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x9.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x9.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x9.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x10.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x10.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x10.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x10.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x10.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x10.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x10.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x10.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x10.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x11.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x11.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x11.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x11.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x11.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x11.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x11.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x11.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x11.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x12.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x12.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x12.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x12.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x12.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x12.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x12.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x12.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x12.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x13.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x13.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x13.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x13.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x13.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x13.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x13.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x13.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x13.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x14.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x14.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x14.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x14.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x14.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x14.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x14.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x14.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x14.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x15.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x15.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x15.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x15.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x15.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x15.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x15.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x15.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x15.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x16.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x16.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x16.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x16.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x16.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x16.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x16.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x16.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x16.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x17.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x17.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x17.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x17.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x17.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x17.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x17.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x17.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x17.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x18.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x18.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x18.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x18.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x18.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x18.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x18.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x18.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x18.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x19.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x19.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x19.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x19.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x19.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x19.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x19.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x19.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x19.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x20.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x20.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x20.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x20.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x20.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x20.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x20.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x20.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x20.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x21.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x21.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x21.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x21.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x21.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x21.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x21.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x21.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x21.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x22.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x22.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x22.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x22.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x22.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x22.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x22.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x22.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x22.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x23.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x23.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x23.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x23.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x23.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x23.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x23.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x23.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x23.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x24.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x24.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x24.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x24.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x24.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x24.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x24.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x24.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x24.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x25.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x25.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x25.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x25.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x25.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x25.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x25.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x25.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x25.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x26.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x26.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x26.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x26.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x26.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x26.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x26.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x26.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x26.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x27.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x27.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x27.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x27.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x27.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x27.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x27.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x27.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x27.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x28.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x28.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x28.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x28.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x28.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x28.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x28.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x28.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x28.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x29.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x29.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x29.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x29.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x29.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x29.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x29.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x29.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x29.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x30.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x30.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x30.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x30.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x30.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x30.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x30.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x30.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x30.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x31.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x31.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x31.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x31.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x31.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x31.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x31.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x31.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x31.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x32.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x32.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x32.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x32.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x32.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x32.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x32.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x32.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x32.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x33.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x33.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x33.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x33.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x33.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x33.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x33.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x33.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x33.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x34.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x34.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x34.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x34.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x34.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x34.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x34.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x34.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x34.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x35.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x35.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x35.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x35.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x35.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x35.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x35.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x35.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x35.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x36.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x36.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x36.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x36.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x36.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x36.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x36.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x36.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x36.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x37.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x37.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x37.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x37.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x37.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x37.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x37.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x37.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x37.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x38.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x38.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x38.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x38.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x38.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x38.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x38.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x38.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x38.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x39.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x39.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x39.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x39.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x39.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x39.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x39.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x39.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x39.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x40.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x40.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x40.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x40.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x40.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x40.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x40.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x40.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x40.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x41.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x41.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x41.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x41.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x41.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x41.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x41.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x41.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x41.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x42.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x42.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x42.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x42.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x42.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x42.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x42.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x42.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x42.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x43.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x43.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x43.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x43.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x43.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x43.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x43.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x43.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x43.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x44.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x44.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x44.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x44.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x44.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x44.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x44.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x44.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x44.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x45.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x45.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x45.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x45.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x45.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x45.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x45.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x45.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x45.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x46.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x46.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x46.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x46.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x46.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x46.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x46.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x46.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x46.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x47.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x47.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x47.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x47.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x47.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x47.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x47.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x47.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x47.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x48.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x48.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x48.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x48.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x48.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x48.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x48.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x48.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x48.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x49.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x49.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x49.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x49.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x49.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x49.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x49.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x49.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x49.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x50.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x50.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x50.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x50.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x50.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x50.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x50.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x50.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x50.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x51.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x51.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x51.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x51.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x51.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x51.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x51.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x51.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x51.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x52.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x52.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x52.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x52.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x52.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x52.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x52.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x52.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x52.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x53.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x53.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x53.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x53.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x53.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x53.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x53.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x53.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x53.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x54.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x54.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x54.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x54.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x54.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x54.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x54.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x54.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x54.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x55.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x55.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x55.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x55.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x55.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x55.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x55.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x55.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x55.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x56.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x56.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x56.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x56.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x56.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x56.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x56.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x56.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x56.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x57.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x57.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x57.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x57.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x57.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x57.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x57.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x57.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x57.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x58.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x58.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x58.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x58.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x58.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x58.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x58.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x58.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x58.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x59.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x59.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x59.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x59.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x59.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x59.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x59.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x59.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x59.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x60.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x60.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x60.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x60.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x60.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x60.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x60.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x60.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x60.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x61.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x61.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x61.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x61.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x61.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x61.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x61.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x61.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x61.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x62.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x62.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x62.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x62.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x62.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x62.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x62.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x62.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x62.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x63.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x63.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x63.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x63.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x63.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x63.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x63.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x63.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x63.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x64.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x64.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x64.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x64.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x64.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x64.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x64.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x64.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x64.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x65.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x65.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x65.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x65.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x65.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x65.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x65.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x65.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x65.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x66.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x66.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x66.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x66.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x66.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x66.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x66.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x66.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x66.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x67.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x67.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x67.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x67.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x67.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x67.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x67.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x67.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x67.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x68.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x68.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x68.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x68.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x68.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x68.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x68.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x68.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x68.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x69.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x69.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x69.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x69.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x69.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x69.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x69.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x69.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x69.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x70.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x70.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x70.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x70.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x70.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x70.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x70.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x70.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x70.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x71.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x71.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x71.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x71.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x71.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x71.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x71.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x71.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x71.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x72.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x72.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x72.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x72.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x72.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x72.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x72.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x72.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x72.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x73.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x73.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x73.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x73.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x73.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x73.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x73.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x73.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x73.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x74.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x74.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x74.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x74.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x74.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x74.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x74.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x74.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x74.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x75.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x75.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x75.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x75.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x75.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x75.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x75.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x75.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x75.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x76.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x76.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x76.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x76.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x76.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x76.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x76.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x76.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x76.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x77.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x77.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x77.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x77.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x77.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x77.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x77.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x77.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x77.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x78.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x78.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x78.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x78.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x78.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x78.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x78.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x78.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x78.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x79.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x79.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x79.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x79.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x79.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x79.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x79.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x79.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x79.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x80.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x80.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x80.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x80.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x80.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x80.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x80.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x80.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x80.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x81.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x81.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x81.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x81.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x81.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x81.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x81.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x81.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x81.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x82.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x82.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x82.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x82.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x82.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x82.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x82.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x82.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x82.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x83.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x83.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x83.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x83.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x83.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x83.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x83.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x83.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x83.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x84.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x84.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x84.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x84.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x84.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x84.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x84.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x84.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x84.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x85.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x85.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x85.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x85.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x85.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x85.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x85.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x85.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x85.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x86.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x86.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x86.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x86.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x86.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x86.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x86.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x86.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x86.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x87.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x87.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x87.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x87.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x87.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x87.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x87.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x87.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x87.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x88.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x88.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x88.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x88.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x88.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x88.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x88.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x88.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x88.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x89.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x89.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x89.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x89.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x89.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x89.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x89.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x89.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x89.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x90.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x90.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x90.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x90.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x90.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x90.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x90.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x90.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x90.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x91.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x91.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x91.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x91.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x91.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x91.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x91.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x91.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x91.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x92.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x92.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x92.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x92.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x92.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x92.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x92.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x92.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x92.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x93.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x93.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x93.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x93.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x93.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x93.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x93.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x93.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x93.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x94.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x94.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x94.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x94.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x94.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x94.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x94.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x94.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x94.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x95.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x95.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x95.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x95.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x95.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x95.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x95.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x95.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x95.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x96.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x96.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x96.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x96.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x96.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x96.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x96.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x96.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x96.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x97.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x97.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x97.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x97.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x97.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x97.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x97.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x97.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x97.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x98.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x98.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x98.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x98.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x98.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x98.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x98.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x98.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x98.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x99.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x99.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x99.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x99.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x99.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x99.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x99.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x99.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x99.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x100.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x100.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x100.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x100.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x100.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x100.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x100.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x100.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x100.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x101.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x101.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x101.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x101.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x101.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x101.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x101.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x101.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x101.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x102.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x102.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x102.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x102.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x102.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x102.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x102.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x102.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x102.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x103.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x103.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x103.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x103.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x103.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x103.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x103.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x103.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x103.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x104.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x104.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x104.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x104.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x104.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x104.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x104.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x104.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x104.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x105.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x105.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x105.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x105.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x105.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x105.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x105.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x105.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x105.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x106.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x106.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x106.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x106.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x106.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x106.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x106.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x106.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x106.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x107.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x107.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x107.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x107.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x107.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x107.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x107.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x107.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x107.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x108.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x108.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x108.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x108.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x108.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x108.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x108.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x108.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x108.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x109.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x109.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x109.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x109.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x109.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x109.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x109.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x109.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x109.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x110.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x110.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x110.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x110.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x110.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x110.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x110.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x110.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x110.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x111.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x111.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x111.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x111.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x111.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x111.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x111.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x111.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x111.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x112.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x112.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x112.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x112.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x112.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x112.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x112.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x112.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x112.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x113.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x113.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x113.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x113.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x113.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x113.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x113.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x113.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x113.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x114.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x114.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x114.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x114.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x114.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x114.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x114.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x114.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x114.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x115.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x115.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x115.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x115.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x115.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x115.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x115.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x115.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x115.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x116.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x116.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x116.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x116.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x116.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x116.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x116.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x116.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x116.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x117.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x117.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x117.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x117.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x117.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x117.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x117.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x117.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x117.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x118.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x118.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x118.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x118.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x118.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x118.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x118.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x118.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x118.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x119.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x119.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x119.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x119.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x119.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x119.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x119.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x119.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x119.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x120.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x120.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x120.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x120.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x120.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x120.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x120.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x120.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x120.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x121.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x121.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x121.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x121.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x121.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x121.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x121.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x121.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x121.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x122.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x122.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x122.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x122.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x122.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x122.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x122.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x122.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x122.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x123.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x123.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x123.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x123.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x123.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x123.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x123.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x123.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x123.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x124.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x124.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x124.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x124.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x124.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x124.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x124.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x124.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x124.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x125.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x125.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x125.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x125.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x125.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x125.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x125.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x125.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x125.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x126.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x126.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x126.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x126.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x126.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x126.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x126.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x126.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x126.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x127.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x127.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x127.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x127.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x127.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x127.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x127.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x127.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x127.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x128.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x128.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x128.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x128.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x128.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x128.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x128.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x128.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x128.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x129.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x129.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x129.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x129.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x129.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x129.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x129.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x129.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x129.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x130.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x130.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x130.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x130.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x130.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x130.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x130.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x130.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x130.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x131.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x131.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x131.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x131.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x131.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x131.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x131.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x131.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x131.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x132.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x132.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x132.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x132.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x132.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x132.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x132.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x132.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x132.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x133.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x133.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x133.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x133.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x133.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x133.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x133.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x133.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x133.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x134.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x134.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x134.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x134.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x134.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x134.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x134.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x134.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x134.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x135.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x135.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x135.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x135.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x135.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x135.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x135.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x135.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x135.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x136.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x136.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x136.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x136.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x136.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x136.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x136.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x136.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x136.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x137.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x137.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x137.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x137.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x137.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x137.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x137.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x137.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x137.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x138.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x138.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x138.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x138.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x138.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x138.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x138.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x138.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x138.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x139.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x139.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x139.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x139.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x139.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x139.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x139.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x139.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x139.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x140.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x140.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x140.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x140.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x140.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x140.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x140.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x140.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x140.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x141.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x141.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x141.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x141.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x141.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x141.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x141.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x141.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x141.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x142.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x142.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x142.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x142.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x142.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x142.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x142.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x142.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x142.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x143.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x143.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x143.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x143.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x143.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x143.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x143.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x143.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x143.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x144.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x144.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x144.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x144.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x144.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x144.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x144.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x144.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x144.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x145.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x145.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x145.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x145.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x145.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x145.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x145.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x145.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x145.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x146.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x146.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x146.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x146.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x146.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x146.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x146.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x146.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x146.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x147.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x147.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x147.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x147.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x147.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x147.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x147.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x147.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x147.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x148.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x148.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x148.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x148.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x148.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x148.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x148.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x148.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x148.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x149.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x149.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x149.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x149.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x149.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x149.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x149.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x149.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x149.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x150.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x150.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x150.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x150.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x150.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x150.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x150.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x150.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x150.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x151.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x151.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x151.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x151.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x151.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x151.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x151.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x151.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x151.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x152.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x152.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x152.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x152.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x152.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x152.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x152.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x152.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x152.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x153.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x153.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x153.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x153.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x153.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x153.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x153.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x153.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x153.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x154.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x154.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x154.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x154.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x154.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x154.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x154.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x154.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x154.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x155.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x155.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x155.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x155.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x155.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x155.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x155.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x155.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x155.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs] @m.x156.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vth] @m.x156.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vgsteff] @m.x156.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdsat] @m.x156.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[vdseff] @m.x156.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[isub] @m.x156.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[id] @m.x156.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gm] @m.x156.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gds] @m.x156.xmain1.msky130_fd_pr__pfet_g5v0d16v0__base[gmbs]
* reltol: 1e-3
x1 d1 g1 0 b1 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd1 d1 0 -1.25
vg1 g1 0 0
vb1 b1 0 0
x2 d2 g2 0 b2 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd2 d2 0 -1.25
vg2 g2 0 -0.416666667
vb2 b2 0 0
x3 d3 g3 0 b3 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd3 d3 0 -1.25
vg3 g3 0 -0.833333333
vb3 b3 0 0
x4 d4 g4 0 b4 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd4 d4 0 -1.25
vg4 g4 0 -1.25
vb4 b4 0 0
x5 d5 g5 0 b5 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd5 d5 0 -1.25
vg5 g5 0 -1.666666667
vb5 b5 0 0
x6 d6 g6 0 b6 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd6 d6 0 -1.25
vg6 g6 0 -2.083333333
vb6 b6 0 0
x7 d7 g7 0 b7 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd7 d7 0 -1.25
vg7 g7 0 -2.5
vb7 b7 0 0
x8 d8 g8 0 b8 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd8 d8 0 -1.25
vg8 g8 0 -2.916666667
vb8 b8 0 0
x9 d9 g9 0 b9 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd9 d9 0 -1.25
vg9 g9 0 -3.333333333
vb9 b9 0 0
x10 d10 g10 0 b10 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd10 d10 0 -1.25
vg10 g10 0 -3.75
vb10 b10 0 0
x11 d11 g11 0 b11 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd11 d11 0 -1.25
vg11 g11 0 -4.166666667
vb11 b11 0 0
x12 d12 g12 0 b12 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd12 d12 0 -1.25
vg12 g12 0 -4.583333333
vb12 b12 0 0
x13 d13 g13 0 b13 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd13 d13 0 -1.25
vg13 g13 0 -5
vb13 b13 0 0
x14 d14 g14 0 b14 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd14 d14 0 -2.5
vg14 g14 0 0
vb14 b14 0 0
x15 d15 g15 0 b15 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd15 d15 0 -2.5
vg15 g15 0 -0.416666667
vb15 b15 0 0
x16 d16 g16 0 b16 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd16 d16 0 -2.5
vg16 g16 0 -0.833333333
vb16 b16 0 0
x17 d17 g17 0 b17 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd17 d17 0 -2.5
vg17 g17 0 -1.25
vb17 b17 0 0
x18 d18 g18 0 b18 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd18 d18 0 -2.5
vg18 g18 0 -1.666666667
vb18 b18 0 0
x19 d19 g19 0 b19 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd19 d19 0 -2.5
vg19 g19 0 -2.083333333
vb19 b19 0 0
x20 d20 g20 0 b20 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd20 d20 0 -2.5
vg20 g20 0 -2.5
vb20 b20 0 0
x21 d21 g21 0 b21 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd21 d21 0 -2.5
vg21 g21 0 -2.916666667
vb21 b21 0 0
x22 d22 g22 0 b22 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd22 d22 0 -2.5
vg22 g22 0 -3.333333333
vb22 b22 0 0
x23 d23 g23 0 b23 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd23 d23 0 -2.5
vg23 g23 0 -3.75
vb23 b23 0 0
x24 d24 g24 0 b24 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd24 d24 0 -2.5
vg24 g24 0 -4.166666667
vb24 b24 0 0
x25 d25 g25 0 b25 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd25 d25 0 -2.5
vg25 g25 0 -4.583333333
vb25 b25 0 0
x26 d26 g26 0 b26 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd26 d26 0 -2.5
vg26 g26 0 -5
vb26 b26 0 0
x27 d27 g27 0 b27 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd27 d27 0 -3.75
vg27 g27 0 0
vb27 b27 0 0
x28 d28 g28 0 b28 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd28 d28 0 -3.75
vg28 g28 0 -0.416666667
vb28 b28 0 0
x29 d29 g29 0 b29 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd29 d29 0 -3.75
vg29 g29 0 -0.833333333
vb29 b29 0 0
x30 d30 g30 0 b30 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd30 d30 0 -3.75
vg30 g30 0 -1.25
vb30 b30 0 0
x31 d31 g31 0 b31 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd31 d31 0 -3.75
vg31 g31 0 -1.666666667
vb31 b31 0 0
x32 d32 g32 0 b32 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd32 d32 0 -3.75
vg32 g32 0 -2.083333333
vb32 b32 0 0
x33 d33 g33 0 b33 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd33 d33 0 -3.75
vg33 g33 0 -2.5
vb33 b33 0 0
x34 d34 g34 0 b34 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd34 d34 0 -3.75
vg34 g34 0 -2.916666667
vb34 b34 0 0
x35 d35 g35 0 b35 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd35 d35 0 -3.75
vg35 g35 0 -3.333333333
vb35 b35 0 0
x36 d36 g36 0 b36 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd36 d36 0 -3.75
vg36 g36 0 -3.75
vb36 b36 0 0
x37 d37 g37 0 b37 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd37 d37 0 -3.75
vg37 g37 0 -4.166666667
vb37 b37 0 0
x38 d38 g38 0 b38 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd38 d38 0 -3.75
vg38 g38 0 -4.583333333
vb38 b38 0 0
x39 d39 g39 0 b39 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd39 d39 0 -3.75
vg39 g39 0 -5
vb39 b39 0 0
x40 d40 g40 0 b40 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd40 d40 0 -5
vg40 g40 0 0
vb40 b40 0 0
x41 d41 g41 0 b41 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd41 d41 0 -5
vg41 g41 0 -0.416666667
vb41 b41 0 0
x42 d42 g42 0 b42 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd42 d42 0 -5
vg42 g42 0 -0.833333333
vb42 b42 0 0
x43 d43 g43 0 b43 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd43 d43 0 -5
vg43 g43 0 -1.25
vb43 b43 0 0
x44 d44 g44 0 b44 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd44 d44 0 -5
vg44 g44 0 -1.666666667
vb44 b44 0 0
x45 d45 g45 0 b45 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd45 d45 0 -5
vg45 g45 0 -2.083333333
vb45 b45 0 0
x46 d46 g46 0 b46 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd46 d46 0 -5
vg46 g46 0 -2.5
vb46 b46 0 0
x47 d47 g47 0 b47 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd47 d47 0 -5
vg47 g47 0 -2.916666667
vb47 b47 0 0
x48 d48 g48 0 b48 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd48 d48 0 -5
vg48 g48 0 -3.333333333
vb48 b48 0 0
x49 d49 g49 0 b49 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd49 d49 0 -5
vg49 g49 0 -3.75
vb49 b49 0 0
x50 d50 g50 0 b50 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd50 d50 0 -5
vg50 g50 0 -4.166666667
vb50 b50 0 0
x51 d51 g51 0 b51 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd51 d51 0 -5
vg51 g51 0 -4.583333333
vb51 b51 0 0
x52 d52 g52 0 b52 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd52 d52 0 -5
vg52 g52 0 -5
vb52 b52 0 0
x53 d53 g53 0 b53 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd53 d53 0 -1.25
vg53 g53 0 0
vb53 b53 0 2.5
x54 d54 g54 0 b54 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd54 d54 0 -1.25
vg54 g54 0 -0.416666667
vb54 b54 0 2.5
x55 d55 g55 0 b55 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd55 d55 0 -1.25
vg55 g55 0 -0.833333333
vb55 b55 0 2.5
x56 d56 g56 0 b56 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd56 d56 0 -1.25
vg56 g56 0 -1.25
vb56 b56 0 2.5
x57 d57 g57 0 b57 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd57 d57 0 -1.25
vg57 g57 0 -1.666666667
vb57 b57 0 2.5
x58 d58 g58 0 b58 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd58 d58 0 -1.25
vg58 g58 0 -2.083333333
vb58 b58 0 2.5
x59 d59 g59 0 b59 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd59 d59 0 -1.25
vg59 g59 0 -2.5
vb59 b59 0 2.5
x60 d60 g60 0 b60 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd60 d60 0 -1.25
vg60 g60 0 -2.916666667
vb60 b60 0 2.5
x61 d61 g61 0 b61 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd61 d61 0 -1.25
vg61 g61 0 -3.333333333
vb61 b61 0 2.5
x62 d62 g62 0 b62 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd62 d62 0 -1.25
vg62 g62 0 -3.75
vb62 b62 0 2.5
x63 d63 g63 0 b63 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd63 d63 0 -1.25
vg63 g63 0 -4.166666667
vb63 b63 0 2.5
x64 d64 g64 0 b64 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd64 d64 0 -1.25
vg64 g64 0 -4.583333333
vb64 b64 0 2.5
x65 d65 g65 0 b65 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd65 d65 0 -1.25
vg65 g65 0 -5
vb65 b65 0 2.5
x66 d66 g66 0 b66 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd66 d66 0 -2.5
vg66 g66 0 0
vb66 b66 0 2.5
x67 d67 g67 0 b67 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd67 d67 0 -2.5
vg67 g67 0 -0.416666667
vb67 b67 0 2.5
x68 d68 g68 0 b68 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd68 d68 0 -2.5
vg68 g68 0 -0.833333333
vb68 b68 0 2.5
x69 d69 g69 0 b69 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd69 d69 0 -2.5
vg69 g69 0 -1.25
vb69 b69 0 2.5
x70 d70 g70 0 b70 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd70 d70 0 -2.5
vg70 g70 0 -1.666666667
vb70 b70 0 2.5
x71 d71 g71 0 b71 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd71 d71 0 -2.5
vg71 g71 0 -2.083333333
vb71 b71 0 2.5
x72 d72 g72 0 b72 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd72 d72 0 -2.5
vg72 g72 0 -2.5
vb72 b72 0 2.5
x73 d73 g73 0 b73 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd73 d73 0 -2.5
vg73 g73 0 -2.916666667
vb73 b73 0 2.5
x74 d74 g74 0 b74 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd74 d74 0 -2.5
vg74 g74 0 -3.333333333
vb74 b74 0 2.5
x75 d75 g75 0 b75 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd75 d75 0 -2.5
vg75 g75 0 -3.75
vb75 b75 0 2.5
x76 d76 g76 0 b76 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd76 d76 0 -2.5
vg76 g76 0 -4.166666667
vb76 b76 0 2.5
x77 d77 g77 0 b77 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd77 d77 0 -2.5
vg77 g77 0 -4.583333333
vb77 b77 0 2.5
x78 d78 g78 0 b78 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd78 d78 0 -2.5
vg78 g78 0 -5
vb78 b78 0 2.5
x79 d79 g79 0 b79 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd79 d79 0 -3.75
vg79 g79 0 0
vb79 b79 0 2.5
x80 d80 g80 0 b80 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd80 d80 0 -3.75
vg80 g80 0 -0.416666667
vb80 b80 0 2.5
x81 d81 g81 0 b81 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd81 d81 0 -3.75
vg81 g81 0 -0.833333333
vb81 b81 0 2.5
x82 d82 g82 0 b82 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd82 d82 0 -3.75
vg82 g82 0 -1.25
vb82 b82 0 2.5
x83 d83 g83 0 b83 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd83 d83 0 -3.75
vg83 g83 0 -1.666666667
vb83 b83 0 2.5
x84 d84 g84 0 b84 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd84 d84 0 -3.75
vg84 g84 0 -2.083333333
vb84 b84 0 2.5
x85 d85 g85 0 b85 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd85 d85 0 -3.75
vg85 g85 0 -2.5
vb85 b85 0 2.5
x86 d86 g86 0 b86 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd86 d86 0 -3.75
vg86 g86 0 -2.916666667
vb86 b86 0 2.5
x87 d87 g87 0 b87 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd87 d87 0 -3.75
vg87 g87 0 -3.333333333
vb87 b87 0 2.5
x88 d88 g88 0 b88 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd88 d88 0 -3.75
vg88 g88 0 -3.75
vb88 b88 0 2.5
x89 d89 g89 0 b89 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd89 d89 0 -3.75
vg89 g89 0 -4.166666667
vb89 b89 0 2.5
x90 d90 g90 0 b90 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd90 d90 0 -3.75
vg90 g90 0 -4.583333333
vb90 b90 0 2.5
x91 d91 g91 0 b91 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd91 d91 0 -3.75
vg91 g91 0 -5
vb91 b91 0 2.5
x92 d92 g92 0 b92 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd92 d92 0 -5
vg92 g92 0 0
vb92 b92 0 2.5
x93 d93 g93 0 b93 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd93 d93 0 -5
vg93 g93 0 -0.416666667
vb93 b93 0 2.5
x94 d94 g94 0 b94 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd94 d94 0 -5
vg94 g94 0 -0.833333333
vb94 b94 0 2.5
x95 d95 g95 0 b95 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd95 d95 0 -5
vg95 g95 0 -1.25
vb95 b95 0 2.5
x96 d96 g96 0 b96 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd96 d96 0 -5
vg96 g96 0 -1.666666667
vb96 b96 0 2.5
x97 d97 g97 0 b97 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd97 d97 0 -5
vg97 g97 0 -2.083333333
vb97 b97 0 2.5
x98 d98 g98 0 b98 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd98 d98 0 -5
vg98 g98 0 -2.5
vb98 b98 0 2.5
x99 d99 g99 0 b99 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd99 d99 0 -5
vg99 g99 0 -2.916666667
vb99 b99 0 2.5
x100 d100 g100 0 b100 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd100 d100 0 -5
vg100 g100 0 -3.333333333
vb100 b100 0 2.5
x101 d101 g101 0 b101 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd101 d101 0 -5
vg101 g101 0 -3.75
vb101 b101 0 2.5
x102 d102 g102 0 b102 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd102 d102 0 -5
vg102 g102 0 -4.166666667
vb102 b102 0 2.5
x103 d103 g103 0 b103 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd103 d103 0 -5
vg103 g103 0 -4.583333333
vb103 b103 0 2.5
x104 d104 g104 0 b104 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd104 d104 0 -5
vg104 g104 0 -5
vb104 b104 0 2.5
x105 d105 g105 0 b105 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd105 d105 0 -1.25
vg105 g105 0 0
vb105 b105 0 5
x106 d106 g106 0 b106 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd106 d106 0 -1.25
vg106 g106 0 -0.416666667
vb106 b106 0 5
x107 d107 g107 0 b107 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd107 d107 0 -1.25
vg107 g107 0 -0.833333333
vb107 b107 0 5
x108 d108 g108 0 b108 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd108 d108 0 -1.25
vg108 g108 0 -1.25
vb108 b108 0 5
x109 d109 g109 0 b109 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd109 d109 0 -1.25
vg109 g109 0 -1.666666667
vb109 b109 0 5
x110 d110 g110 0 b110 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd110 d110 0 -1.25
vg110 g110 0 -2.083333333
vb110 b110 0 5
x111 d111 g111 0 b111 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd111 d111 0 -1.25
vg111 g111 0 -2.5
vb111 b111 0 5
x112 d112 g112 0 b112 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd112 d112 0 -1.25
vg112 g112 0 -2.916666667
vb112 b112 0 5
x113 d113 g113 0 b113 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd113 d113 0 -1.25
vg113 g113 0 -3.333333333
vb113 b113 0 5
x114 d114 g114 0 b114 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd114 d114 0 -1.25
vg114 g114 0 -3.75
vb114 b114 0 5
x115 d115 g115 0 b115 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd115 d115 0 -1.25
vg115 g115 0 -4.166666667
vb115 b115 0 5
x116 d116 g116 0 b116 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd116 d116 0 -1.25
vg116 g116 0 -4.583333333
vb116 b116 0 5
x117 d117 g117 0 b117 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd117 d117 0 -1.25
vg117 g117 0 -5
vb117 b117 0 5
x118 d118 g118 0 b118 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd118 d118 0 -2.5
vg118 g118 0 0
vb118 b118 0 5
x119 d119 g119 0 b119 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd119 d119 0 -2.5
vg119 g119 0 -0.416666667
vb119 b119 0 5
x120 d120 g120 0 b120 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd120 d120 0 -2.5
vg120 g120 0 -0.833333333
vb120 b120 0 5
x121 d121 g121 0 b121 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd121 d121 0 -2.5
vg121 g121 0 -1.25
vb121 b121 0 5
x122 d122 g122 0 b122 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd122 d122 0 -2.5
vg122 g122 0 -1.666666667
vb122 b122 0 5
x123 d123 g123 0 b123 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd123 d123 0 -2.5
vg123 g123 0 -2.083333333
vb123 b123 0 5
x124 d124 g124 0 b124 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd124 d124 0 -2.5
vg124 g124 0 -2.5
vb124 b124 0 5
x125 d125 g125 0 b125 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd125 d125 0 -2.5
vg125 g125 0 -2.916666667
vb125 b125 0 5
x126 d126 g126 0 b126 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd126 d126 0 -2.5
vg126 g126 0 -3.333333333
vb126 b126 0 5
x127 d127 g127 0 b127 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd127 d127 0 -2.5
vg127 g127 0 -3.75
vb127 b127 0 5
x128 d128 g128 0 b128 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd128 d128 0 -2.5
vg128 g128 0 -4.166666667
vb128 b128 0 5
x129 d129 g129 0 b129 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd129 d129 0 -2.5
vg129 g129 0 -4.583333333
vb129 b129 0 5
x130 d130 g130 0 b130 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd130 d130 0 -2.5
vg130 g130 0 -5
vb130 b130 0 5
x131 d131 g131 0 b131 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd131 d131 0 -3.75
vg131 g131 0 0
vb131 b131 0 5
x132 d132 g132 0 b132 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd132 d132 0 -3.75
vg132 g132 0 -0.416666667
vb132 b132 0 5
x133 d133 g133 0 b133 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd133 d133 0 -3.75
vg133 g133 0 -0.833333333
vb133 b133 0 5
x134 d134 g134 0 b134 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd134 d134 0 -3.75
vg134 g134 0 -1.25
vb134 b134 0 5
x135 d135 g135 0 b135 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd135 d135 0 -3.75
vg135 g135 0 -1.666666667
vb135 b135 0 5
x136 d136 g136 0 b136 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd136 d136 0 -3.75
vg136 g136 0 -2.083333333
vb136 b136 0 5
x137 d137 g137 0 b137 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd137 d137 0 -3.75
vg137 g137 0 -2.5
vb137 b137 0 5
x138 d138 g138 0 b138 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd138 d138 0 -3.75
vg138 g138 0 -2.916666667
vb138 b138 0 5
x139 d139 g139 0 b139 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd139 d139 0 -3.75
vg139 g139 0 -3.333333333
vb139 b139 0 5
x140 d140 g140 0 b140 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd140 d140 0 -3.75
vg140 g140 0 -3.75
vb140 b140 0 5
x141 d141 g141 0 b141 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd141 d141 0 -3.75
vg141 g141 0 -4.166666667
vb141 b141 0 5
x142 d142 g142 0 b142 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd142 d142 0 -3.75
vg142 g142 0 -4.583333333
vb142 b142 0 5
x143 d143 g143 0 b143 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd143 d143 0 -3.75
vg143 g143 0 -5
vb143 b143 0 5
x144 d144 g144 0 b144 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd144 d144 0 -5
vg144 g144 0 0
vb144 b144 0 5
x145 d145 g145 0 b145 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd145 d145 0 -5
vg145 g145 0 -0.416666667
vb145 b145 0 5
x146 d146 g146 0 b146 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd146 d146 0 -5
vg146 g146 0 -0.833333333
vb146 b146 0 5
x147 d147 g147 0 b147 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd147 d147 0 -5
vg147 g147 0 -1.25
vb147 b147 0 5
x148 d148 g148 0 b148 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd148 d148 0 -5
vg148 g148 0 -1.666666667
vb148 b148 0 5
x149 d149 g149 0 b149 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd149 d149 0 -5
vg149 g149 0 -2.083333333
vb149 b149 0 5
x150 d150 g150 0 b150 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd150 d150 0 -5
vg150 g150 0 -2.5
vb150 b150 0 5
x151 d151 g151 0 b151 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd151 d151 0 -5
vg151 g151 0 -2.916666667
vb151 b151 0 5
x152 d152 g152 0 b152 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd152 d152 0 -5
vg152 g152 0 -3.333333333
vb152 b152 0 5
x153 d153 g153 0 b153 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd153 d153 0 -5
vg153 g153 0 -3.75
vb153 b153 0 5
x154 d154 g154 0 b154 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd154 d154 0 -5
vg154 g154 0 -4.166666667
vb154 b154 0 5
x155 d155 g155 0 b155 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd155 d155 0 -5
vg155 g155 0 -4.583333333
vb155 b155 0 5
x156 d156 g156 0 b156 sky130_fd_pr__pfet_g5v0d16v0 w=5 l=0.66
vd156 d156 0 -5
vg156 g156 0 -5
vb156 b156 0 5
