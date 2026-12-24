* The pinned sky130 `nfet_20v0_nvt` device at the `tt` corner and 125 C: the default
* grid of docs/models.md at the default geometry of the `device-oracle` catalogue,
* its fixed size. The grid follows the nominal supply of the device, 20 V, and its
* polarity: the gate in 13 steps from 0 V to the supply, the drain in
* 4 steps from a quarter of the supply to the supply; the step of 0 V is left out, since
* behind the resistance the oracle's drain is a node its solve converges, and there
* `vdseff`, `id` and `gm` are that solve's residual, not a model value; the body takes
* 3 steps from 0 V to the reverse bias of the supply; the body outermost, then the drain, then the gate;
* 155 instances: the one at the drain and body biases of the supply and the gate at ground is left out, since
* there the diode `dndrain2` conducts past its breakdown, 66 uA at the drain-to-body bias of 40 V, and its
* current through the drift resistor lowers the drain of the MOSFET by 0.13 V.
* The library gives the device in discrete corner files, which the deck includes beside
* the entry point. The wrapper's drift resistor reads the ports and the voltage at its
* own node next to the MOSFET `m1`; the model-card reader follows it and the comparison
* finds the drain it reads by the secant method. The diode `dndrain2` at the
* internal drain node is left out, as on the other decks of the device.
* The model-card reader (`capsaicin-modelcard`) selects the corner section and the bin
* and evaluates the bin's expressions and geometry terms.
* The nine quantities use the docs/models.md tolerance and floors. The deck needs
* `CAPSAICIN_PDK_SKY130` and is skipped without it.
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0/sky130_fd_pr__nfet_20v0__tt_discrete.corner.spice"
.include "$CAPSAICIN_PDK_SKY130/cells/nfet_20v0_nvt/sky130_fd_pr__nfet_20v0_nvt__tt_discrete.corner.spice"
* open diode: sky130_fd_pr__nfet_20v0_nvt dndrain2
.temp 125
* reltol: 1e-3


* observe: @m.x1.m1[vth] @m.x1.m1[vgsteff] @m.x1.m1[vdsat] @m.x1.m1[vdseff] @m.x1.m1[isub] @m.x1.m1[id] @m.x1.m1[gm] @m.x1.m1[gds] @m.x1.m1[gmbs] @m.x2.m1[vth] @m.x2.m1[vgsteff] @m.x2.m1[vdsat] @m.x2.m1[vdseff] @m.x2.m1[isub] @m.x2.m1[id] @m.x2.m1[gm] @m.x2.m1[gds] @m.x2.m1[gmbs] @m.x3.m1[vth] @m.x3.m1[vgsteff] @m.x3.m1[vdsat] @m.x3.m1[vdseff] @m.x3.m1[isub] @m.x3.m1[id] @m.x3.m1[gm] @m.x3.m1[gds] @m.x3.m1[gmbs] @m.x4.m1[vth] @m.x4.m1[vgsteff] @m.x4.m1[vdsat] @m.x4.m1[vdseff] @m.x4.m1[isub] @m.x4.m1[id] @m.x4.m1[gm] @m.x4.m1[gds] @m.x4.m1[gmbs] @m.x5.m1[vth] @m.x5.m1[vgsteff] @m.x5.m1[vdsat] @m.x5.m1[vdseff] @m.x5.m1[isub] @m.x5.m1[id] @m.x5.m1[gm] @m.x5.m1[gds] @m.x5.m1[gmbs] @m.x6.m1[vth] @m.x6.m1[vgsteff] @m.x6.m1[vdsat] @m.x6.m1[vdseff] @m.x6.m1[isub] @m.x6.m1[id] @m.x6.m1[gm] @m.x6.m1[gds] @m.x6.m1[gmbs] @m.x7.m1[vth] @m.x7.m1[vgsteff] @m.x7.m1[vdsat] @m.x7.m1[vdseff] @m.x7.m1[isub] @m.x7.m1[id] @m.x7.m1[gm] @m.x7.m1[gds] @m.x7.m1[gmbs] @m.x8.m1[vth] @m.x8.m1[vgsteff] @m.x8.m1[vdsat] @m.x8.m1[vdseff] @m.x8.m1[isub] @m.x8.m1[id] @m.x8.m1[gm] @m.x8.m1[gds] @m.x8.m1[gmbs] @m.x9.m1[vth] @m.x9.m1[vgsteff] @m.x9.m1[vdsat] @m.x9.m1[vdseff] @m.x9.m1[isub] @m.x9.m1[id] @m.x9.m1[gm] @m.x9.m1[gds] @m.x9.m1[gmbs] @m.x10.m1[vth] @m.x10.m1[vgsteff] @m.x10.m1[vdsat] @m.x10.m1[vdseff] @m.x10.m1[isub] @m.x10.m1[id] @m.x10.m1[gm] @m.x10.m1[gds] @m.x10.m1[gmbs] @m.x11.m1[vth] @m.x11.m1[vgsteff] @m.x11.m1[vdsat] @m.x11.m1[vdseff] @m.x11.m1[isub] @m.x11.m1[id] @m.x11.m1[gm] @m.x11.m1[gds] @m.x11.m1[gmbs] @m.x12.m1[vth] @m.x12.m1[vgsteff] @m.x12.m1[vdsat] @m.x12.m1[vdseff] @m.x12.m1[isub] @m.x12.m1[id] @m.x12.m1[gm] @m.x12.m1[gds] @m.x12.m1[gmbs] @m.x13.m1[vth] @m.x13.m1[vgsteff] @m.x13.m1[vdsat] @m.x13.m1[vdseff] @m.x13.m1[isub] @m.x13.m1[id] @m.x13.m1[gm] @m.x13.m1[gds] @m.x13.m1[gmbs] @m.x14.m1[vth] @m.x14.m1[vgsteff] @m.x14.m1[vdsat] @m.x14.m1[vdseff] @m.x14.m1[isub] @m.x14.m1[id] @m.x14.m1[gm] @m.x14.m1[gds] @m.x14.m1[gmbs] @m.x15.m1[vth] @m.x15.m1[vgsteff] @m.x15.m1[vdsat] @m.x15.m1[vdseff] @m.x15.m1[isub] @m.x15.m1[id] @m.x15.m1[gm] @m.x15.m1[gds] @m.x15.m1[gmbs] @m.x16.m1[vth] @m.x16.m1[vgsteff] @m.x16.m1[vdsat] @m.x16.m1[vdseff] @m.x16.m1[isub] @m.x16.m1[id] @m.x16.m1[gm] @m.x16.m1[gds] @m.x16.m1[gmbs] @m.x17.m1[vth] @m.x17.m1[vgsteff] @m.x17.m1[vdsat] @m.x17.m1[vdseff] @m.x17.m1[isub] @m.x17.m1[id] @m.x17.m1[gm] @m.x17.m1[gds] @m.x17.m1[gmbs] @m.x18.m1[vth] @m.x18.m1[vgsteff] @m.x18.m1[vdsat] @m.x18.m1[vdseff] @m.x18.m1[isub] @m.x18.m1[id] @m.x18.m1[gm] @m.x18.m1[gds] @m.x18.m1[gmbs] @m.x19.m1[vth] @m.x19.m1[vgsteff] @m.x19.m1[vdsat] @m.x19.m1[vdseff] @m.x19.m1[isub] @m.x19.m1[id] @m.x19.m1[gm] @m.x19.m1[gds] @m.x19.m1[gmbs] @m.x20.m1[vth] @m.x20.m1[vgsteff] @m.x20.m1[vdsat] @m.x20.m1[vdseff] @m.x20.m1[isub] @m.x20.m1[id] @m.x20.m1[gm] @m.x20.m1[gds] @m.x20.m1[gmbs] @m.x21.m1[vth] @m.x21.m1[vgsteff] @m.x21.m1[vdsat] @m.x21.m1[vdseff] @m.x21.m1[isub] @m.x21.m1[id] @m.x21.m1[gm] @m.x21.m1[gds] @m.x21.m1[gmbs] @m.x22.m1[vth] @m.x22.m1[vgsteff] @m.x22.m1[vdsat] @m.x22.m1[vdseff] @m.x22.m1[isub] @m.x22.m1[id] @m.x22.m1[gm] @m.x22.m1[gds] @m.x22.m1[gmbs] @m.x23.m1[vth] @m.x23.m1[vgsteff] @m.x23.m1[vdsat] @m.x23.m1[vdseff] @m.x23.m1[isub] @m.x23.m1[id] @m.x23.m1[gm] @m.x23.m1[gds] @m.x23.m1[gmbs] @m.x24.m1[vth] @m.x24.m1[vgsteff] @m.x24.m1[vdsat] @m.x24.m1[vdseff] @m.x24.m1[isub] @m.x24.m1[id] @m.x24.m1[gm] @m.x24.m1[gds] @m.x24.m1[gmbs] @m.x25.m1[vth] @m.x25.m1[vgsteff] @m.x25.m1[vdsat] @m.x25.m1[vdseff] @m.x25.m1[isub] @m.x25.m1[id] @m.x25.m1[gm] @m.x25.m1[gds] @m.x25.m1[gmbs] @m.x26.m1[vth] @m.x26.m1[vgsteff] @m.x26.m1[vdsat] @m.x26.m1[vdseff] @m.x26.m1[isub] @m.x26.m1[id] @m.x26.m1[gm] @m.x26.m1[gds] @m.x26.m1[gmbs] @m.x27.m1[vth] @m.x27.m1[vgsteff] @m.x27.m1[vdsat] @m.x27.m1[vdseff] @m.x27.m1[isub] @m.x27.m1[id] @m.x27.m1[gm] @m.x27.m1[gds] @m.x27.m1[gmbs] @m.x28.m1[vth] @m.x28.m1[vgsteff] @m.x28.m1[vdsat] @m.x28.m1[vdseff] @m.x28.m1[isub] @m.x28.m1[id] @m.x28.m1[gm] @m.x28.m1[gds] @m.x28.m1[gmbs] @m.x29.m1[vth] @m.x29.m1[vgsteff] @m.x29.m1[vdsat] @m.x29.m1[vdseff] @m.x29.m1[isub] @m.x29.m1[id] @m.x29.m1[gm] @m.x29.m1[gds] @m.x29.m1[gmbs] @m.x30.m1[vth] @m.x30.m1[vgsteff] @m.x30.m1[vdsat] @m.x30.m1[vdseff] @m.x30.m1[isub] @m.x30.m1[id] @m.x30.m1[gm] @m.x30.m1[gds] @m.x30.m1[gmbs] @m.x31.m1[vth] @m.x31.m1[vgsteff] @m.x31.m1[vdsat] @m.x31.m1[vdseff] @m.x31.m1[isub] @m.x31.m1[id] @m.x31.m1[gm] @m.x31.m1[gds] @m.x31.m1[gmbs] @m.x32.m1[vth] @m.x32.m1[vgsteff] @m.x32.m1[vdsat] @m.x32.m1[vdseff] @m.x32.m1[isub] @m.x32.m1[id] @m.x32.m1[gm] @m.x32.m1[gds] @m.x32.m1[gmbs] @m.x33.m1[vth] @m.x33.m1[vgsteff] @m.x33.m1[vdsat] @m.x33.m1[vdseff] @m.x33.m1[isub] @m.x33.m1[id] @m.x33.m1[gm] @m.x33.m1[gds] @m.x33.m1[gmbs] @m.x34.m1[vth] @m.x34.m1[vgsteff] @m.x34.m1[vdsat] @m.x34.m1[vdseff] @m.x34.m1[isub] @m.x34.m1[id] @m.x34.m1[gm] @m.x34.m1[gds] @m.x34.m1[gmbs] @m.x35.m1[vth] @m.x35.m1[vgsteff] @m.x35.m1[vdsat] @m.x35.m1[vdseff] @m.x35.m1[isub] @m.x35.m1[id] @m.x35.m1[gm] @m.x35.m1[gds] @m.x35.m1[gmbs] @m.x36.m1[vth] @m.x36.m1[vgsteff] @m.x36.m1[vdsat] @m.x36.m1[vdseff] @m.x36.m1[isub] @m.x36.m1[id] @m.x36.m1[gm] @m.x36.m1[gds] @m.x36.m1[gmbs] @m.x37.m1[vth] @m.x37.m1[vgsteff] @m.x37.m1[vdsat] @m.x37.m1[vdseff] @m.x37.m1[isub] @m.x37.m1[id] @m.x37.m1[gm] @m.x37.m1[gds] @m.x37.m1[gmbs] @m.x38.m1[vth] @m.x38.m1[vgsteff] @m.x38.m1[vdsat] @m.x38.m1[vdseff] @m.x38.m1[isub] @m.x38.m1[id] @m.x38.m1[gm] @m.x38.m1[gds] @m.x38.m1[gmbs] @m.x39.m1[vth] @m.x39.m1[vgsteff] @m.x39.m1[vdsat] @m.x39.m1[vdseff] @m.x39.m1[isub] @m.x39.m1[id] @m.x39.m1[gm] @m.x39.m1[gds] @m.x39.m1[gmbs] @m.x40.m1[vth] @m.x40.m1[vgsteff] @m.x40.m1[vdsat] @m.x40.m1[vdseff] @m.x40.m1[isub] @m.x40.m1[id] @m.x40.m1[gm] @m.x40.m1[gds] @m.x40.m1[gmbs] @m.x41.m1[vth] @m.x41.m1[vgsteff] @m.x41.m1[vdsat] @m.x41.m1[vdseff] @m.x41.m1[isub] @m.x41.m1[id] @m.x41.m1[gm] @m.x41.m1[gds] @m.x41.m1[gmbs] @m.x42.m1[vth] @m.x42.m1[vgsteff] @m.x42.m1[vdsat] @m.x42.m1[vdseff] @m.x42.m1[isub] @m.x42.m1[id] @m.x42.m1[gm] @m.x42.m1[gds] @m.x42.m1[gmbs] @m.x43.m1[vth] @m.x43.m1[vgsteff] @m.x43.m1[vdsat] @m.x43.m1[vdseff] @m.x43.m1[isub] @m.x43.m1[id] @m.x43.m1[gm] @m.x43.m1[gds] @m.x43.m1[gmbs] @m.x44.m1[vth] @m.x44.m1[vgsteff] @m.x44.m1[vdsat] @m.x44.m1[vdseff] @m.x44.m1[isub] @m.x44.m1[id] @m.x44.m1[gm] @m.x44.m1[gds] @m.x44.m1[gmbs] @m.x45.m1[vth] @m.x45.m1[vgsteff] @m.x45.m1[vdsat] @m.x45.m1[vdseff] @m.x45.m1[isub] @m.x45.m1[id] @m.x45.m1[gm] @m.x45.m1[gds] @m.x45.m1[gmbs] @m.x46.m1[vth] @m.x46.m1[vgsteff] @m.x46.m1[vdsat] @m.x46.m1[vdseff] @m.x46.m1[isub] @m.x46.m1[id] @m.x46.m1[gm] @m.x46.m1[gds] @m.x46.m1[gmbs] @m.x47.m1[vth] @m.x47.m1[vgsteff] @m.x47.m1[vdsat] @m.x47.m1[vdseff] @m.x47.m1[isub] @m.x47.m1[id] @m.x47.m1[gm] @m.x47.m1[gds] @m.x47.m1[gmbs] @m.x48.m1[vth] @m.x48.m1[vgsteff] @m.x48.m1[vdsat] @m.x48.m1[vdseff] @m.x48.m1[isub] @m.x48.m1[id] @m.x48.m1[gm] @m.x48.m1[gds] @m.x48.m1[gmbs] @m.x49.m1[vth] @m.x49.m1[vgsteff] @m.x49.m1[vdsat] @m.x49.m1[vdseff] @m.x49.m1[isub] @m.x49.m1[id] @m.x49.m1[gm] @m.x49.m1[gds] @m.x49.m1[gmbs] @m.x50.m1[vth] @m.x50.m1[vgsteff] @m.x50.m1[vdsat] @m.x50.m1[vdseff] @m.x50.m1[isub] @m.x50.m1[id] @m.x50.m1[gm] @m.x50.m1[gds] @m.x50.m1[gmbs] @m.x51.m1[vth] @m.x51.m1[vgsteff] @m.x51.m1[vdsat] @m.x51.m1[vdseff] @m.x51.m1[isub] @m.x51.m1[id] @m.x51.m1[gm] @m.x51.m1[gds] @m.x51.m1[gmbs] @m.x52.m1[vth] @m.x52.m1[vgsteff] @m.x52.m1[vdsat] @m.x52.m1[vdseff] @m.x52.m1[isub] @m.x52.m1[id] @m.x52.m1[gm] @m.x52.m1[gds] @m.x52.m1[gmbs] @m.x53.m1[vth] @m.x53.m1[vgsteff] @m.x53.m1[vdsat] @m.x53.m1[vdseff] @m.x53.m1[isub] @m.x53.m1[id] @m.x53.m1[gm] @m.x53.m1[gds] @m.x53.m1[gmbs] @m.x54.m1[vth] @m.x54.m1[vgsteff] @m.x54.m1[vdsat] @m.x54.m1[vdseff] @m.x54.m1[isub] @m.x54.m1[id] @m.x54.m1[gm] @m.x54.m1[gds] @m.x54.m1[gmbs] @m.x55.m1[vth] @m.x55.m1[vgsteff] @m.x55.m1[vdsat] @m.x55.m1[vdseff] @m.x55.m1[isub] @m.x55.m1[id] @m.x55.m1[gm] @m.x55.m1[gds] @m.x55.m1[gmbs] @m.x56.m1[vth] @m.x56.m1[vgsteff] @m.x56.m1[vdsat] @m.x56.m1[vdseff] @m.x56.m1[isub] @m.x56.m1[id] @m.x56.m1[gm] @m.x56.m1[gds] @m.x56.m1[gmbs] @m.x57.m1[vth] @m.x57.m1[vgsteff] @m.x57.m1[vdsat] @m.x57.m1[vdseff] @m.x57.m1[isub] @m.x57.m1[id] @m.x57.m1[gm] @m.x57.m1[gds] @m.x57.m1[gmbs] @m.x58.m1[vth] @m.x58.m1[vgsteff] @m.x58.m1[vdsat] @m.x58.m1[vdseff] @m.x58.m1[isub] @m.x58.m1[id] @m.x58.m1[gm] @m.x58.m1[gds] @m.x58.m1[gmbs] @m.x59.m1[vth] @m.x59.m1[vgsteff] @m.x59.m1[vdsat] @m.x59.m1[vdseff] @m.x59.m1[isub] @m.x59.m1[id] @m.x59.m1[gm] @m.x59.m1[gds] @m.x59.m1[gmbs] @m.x60.m1[vth] @m.x60.m1[vgsteff] @m.x60.m1[vdsat] @m.x60.m1[vdseff] @m.x60.m1[isub] @m.x60.m1[id] @m.x60.m1[gm] @m.x60.m1[gds] @m.x60.m1[gmbs] @m.x61.m1[vth] @m.x61.m1[vgsteff] @m.x61.m1[vdsat] @m.x61.m1[vdseff] @m.x61.m1[isub] @m.x61.m1[id] @m.x61.m1[gm] @m.x61.m1[gds] @m.x61.m1[gmbs] @m.x62.m1[vth] @m.x62.m1[vgsteff] @m.x62.m1[vdsat] @m.x62.m1[vdseff] @m.x62.m1[isub] @m.x62.m1[id] @m.x62.m1[gm] @m.x62.m1[gds] @m.x62.m1[gmbs] @m.x63.m1[vth] @m.x63.m1[vgsteff] @m.x63.m1[vdsat] @m.x63.m1[vdseff] @m.x63.m1[isub] @m.x63.m1[id] @m.x63.m1[gm] @m.x63.m1[gds] @m.x63.m1[gmbs] @m.x64.m1[vth] @m.x64.m1[vgsteff] @m.x64.m1[vdsat] @m.x64.m1[vdseff] @m.x64.m1[isub] @m.x64.m1[id] @m.x64.m1[gm] @m.x64.m1[gds] @m.x64.m1[gmbs] @m.x65.m1[vth] @m.x65.m1[vgsteff] @m.x65.m1[vdsat] @m.x65.m1[vdseff] @m.x65.m1[isub] @m.x65.m1[id] @m.x65.m1[gm] @m.x65.m1[gds] @m.x65.m1[gmbs] @m.x66.m1[vth] @m.x66.m1[vgsteff] @m.x66.m1[vdsat] @m.x66.m1[vdseff] @m.x66.m1[isub] @m.x66.m1[id] @m.x66.m1[gm] @m.x66.m1[gds] @m.x66.m1[gmbs] @m.x67.m1[vth] @m.x67.m1[vgsteff] @m.x67.m1[vdsat] @m.x67.m1[vdseff] @m.x67.m1[isub] @m.x67.m1[id] @m.x67.m1[gm] @m.x67.m1[gds] @m.x67.m1[gmbs] @m.x68.m1[vth] @m.x68.m1[vgsteff] @m.x68.m1[vdsat] @m.x68.m1[vdseff] @m.x68.m1[isub] @m.x68.m1[id] @m.x68.m1[gm] @m.x68.m1[gds] @m.x68.m1[gmbs] @m.x69.m1[vth] @m.x69.m1[vgsteff] @m.x69.m1[vdsat] @m.x69.m1[vdseff] @m.x69.m1[isub] @m.x69.m1[id] @m.x69.m1[gm] @m.x69.m1[gds] @m.x69.m1[gmbs] @m.x70.m1[vth] @m.x70.m1[vgsteff] @m.x70.m1[vdsat] @m.x70.m1[vdseff] @m.x70.m1[isub] @m.x70.m1[id] @m.x70.m1[gm] @m.x70.m1[gds] @m.x70.m1[gmbs] @m.x71.m1[vth] @m.x71.m1[vgsteff] @m.x71.m1[vdsat] @m.x71.m1[vdseff] @m.x71.m1[isub] @m.x71.m1[id] @m.x71.m1[gm] @m.x71.m1[gds] @m.x71.m1[gmbs] @m.x72.m1[vth] @m.x72.m1[vgsteff] @m.x72.m1[vdsat] @m.x72.m1[vdseff] @m.x72.m1[isub] @m.x72.m1[id] @m.x72.m1[gm] @m.x72.m1[gds] @m.x72.m1[gmbs] @m.x73.m1[vth] @m.x73.m1[vgsteff] @m.x73.m1[vdsat] @m.x73.m1[vdseff] @m.x73.m1[isub] @m.x73.m1[id] @m.x73.m1[gm] @m.x73.m1[gds] @m.x73.m1[gmbs] @m.x74.m1[vth] @m.x74.m1[vgsteff] @m.x74.m1[vdsat] @m.x74.m1[vdseff] @m.x74.m1[isub] @m.x74.m1[id] @m.x74.m1[gm] @m.x74.m1[gds] @m.x74.m1[gmbs] @m.x75.m1[vth] @m.x75.m1[vgsteff] @m.x75.m1[vdsat] @m.x75.m1[vdseff] @m.x75.m1[isub] @m.x75.m1[id] @m.x75.m1[gm] @m.x75.m1[gds] @m.x75.m1[gmbs] @m.x76.m1[vth] @m.x76.m1[vgsteff] @m.x76.m1[vdsat] @m.x76.m1[vdseff] @m.x76.m1[isub] @m.x76.m1[id] @m.x76.m1[gm] @m.x76.m1[gds] @m.x76.m1[gmbs] @m.x77.m1[vth] @m.x77.m1[vgsteff] @m.x77.m1[vdsat] @m.x77.m1[vdseff] @m.x77.m1[isub] @m.x77.m1[id] @m.x77.m1[gm] @m.x77.m1[gds] @m.x77.m1[gmbs] @m.x78.m1[vth] @m.x78.m1[vgsteff] @m.x78.m1[vdsat] @m.x78.m1[vdseff] @m.x78.m1[isub] @m.x78.m1[id] @m.x78.m1[gm] @m.x78.m1[gds] @m.x78.m1[gmbs] @m.x79.m1[vth] @m.x79.m1[vgsteff] @m.x79.m1[vdsat] @m.x79.m1[vdseff] @m.x79.m1[isub] @m.x79.m1[id] @m.x79.m1[gm] @m.x79.m1[gds] @m.x79.m1[gmbs] @m.x80.m1[vth] @m.x80.m1[vgsteff] @m.x80.m1[vdsat] @m.x80.m1[vdseff] @m.x80.m1[isub] @m.x80.m1[id] @m.x80.m1[gm] @m.x80.m1[gds] @m.x80.m1[gmbs] @m.x81.m1[vth] @m.x81.m1[vgsteff] @m.x81.m1[vdsat] @m.x81.m1[vdseff] @m.x81.m1[isub] @m.x81.m1[id] @m.x81.m1[gm] @m.x81.m1[gds] @m.x81.m1[gmbs] @m.x82.m1[vth] @m.x82.m1[vgsteff] @m.x82.m1[vdsat] @m.x82.m1[vdseff] @m.x82.m1[isub] @m.x82.m1[id] @m.x82.m1[gm] @m.x82.m1[gds] @m.x82.m1[gmbs] @m.x83.m1[vth] @m.x83.m1[vgsteff] @m.x83.m1[vdsat] @m.x83.m1[vdseff] @m.x83.m1[isub] @m.x83.m1[id] @m.x83.m1[gm] @m.x83.m1[gds] @m.x83.m1[gmbs] @m.x84.m1[vth] @m.x84.m1[vgsteff] @m.x84.m1[vdsat] @m.x84.m1[vdseff] @m.x84.m1[isub] @m.x84.m1[id] @m.x84.m1[gm] @m.x84.m1[gds] @m.x84.m1[gmbs] @m.x85.m1[vth] @m.x85.m1[vgsteff] @m.x85.m1[vdsat] @m.x85.m1[vdseff] @m.x85.m1[isub] @m.x85.m1[id] @m.x85.m1[gm] @m.x85.m1[gds] @m.x85.m1[gmbs] @m.x86.m1[vth] @m.x86.m1[vgsteff] @m.x86.m1[vdsat] @m.x86.m1[vdseff] @m.x86.m1[isub] @m.x86.m1[id] @m.x86.m1[gm] @m.x86.m1[gds] @m.x86.m1[gmbs] @m.x87.m1[vth] @m.x87.m1[vgsteff] @m.x87.m1[vdsat] @m.x87.m1[vdseff] @m.x87.m1[isub] @m.x87.m1[id] @m.x87.m1[gm] @m.x87.m1[gds] @m.x87.m1[gmbs] @m.x88.m1[vth] @m.x88.m1[vgsteff] @m.x88.m1[vdsat] @m.x88.m1[vdseff] @m.x88.m1[isub] @m.x88.m1[id] @m.x88.m1[gm] @m.x88.m1[gds] @m.x88.m1[gmbs] @m.x89.m1[vth] @m.x89.m1[vgsteff] @m.x89.m1[vdsat] @m.x89.m1[vdseff] @m.x89.m1[isub] @m.x89.m1[id] @m.x89.m1[gm] @m.x89.m1[gds] @m.x89.m1[gmbs] @m.x90.m1[vth] @m.x90.m1[vgsteff] @m.x90.m1[vdsat] @m.x90.m1[vdseff] @m.x90.m1[isub] @m.x90.m1[id] @m.x90.m1[gm] @m.x90.m1[gds] @m.x90.m1[gmbs] @m.x91.m1[vth] @m.x91.m1[vgsteff] @m.x91.m1[vdsat] @m.x91.m1[vdseff] @m.x91.m1[isub] @m.x91.m1[id] @m.x91.m1[gm] @m.x91.m1[gds] @m.x91.m1[gmbs] @m.x92.m1[vth] @m.x92.m1[vgsteff] @m.x92.m1[vdsat] @m.x92.m1[vdseff] @m.x92.m1[isub] @m.x92.m1[id] @m.x92.m1[gm] @m.x92.m1[gds] @m.x92.m1[gmbs] @m.x93.m1[vth] @m.x93.m1[vgsteff] @m.x93.m1[vdsat] @m.x93.m1[vdseff] @m.x93.m1[isub] @m.x93.m1[id] @m.x93.m1[gm] @m.x93.m1[gds] @m.x93.m1[gmbs] @m.x94.m1[vth] @m.x94.m1[vgsteff] @m.x94.m1[vdsat] @m.x94.m1[vdseff] @m.x94.m1[isub] @m.x94.m1[id] @m.x94.m1[gm] @m.x94.m1[gds] @m.x94.m1[gmbs] @m.x95.m1[vth] @m.x95.m1[vgsteff] @m.x95.m1[vdsat] @m.x95.m1[vdseff] @m.x95.m1[isub] @m.x95.m1[id] @m.x95.m1[gm] @m.x95.m1[gds] @m.x95.m1[gmbs] @m.x96.m1[vth] @m.x96.m1[vgsteff] @m.x96.m1[vdsat] @m.x96.m1[vdseff] @m.x96.m1[isub] @m.x96.m1[id] @m.x96.m1[gm] @m.x96.m1[gds] @m.x96.m1[gmbs] @m.x97.m1[vth] @m.x97.m1[vgsteff] @m.x97.m1[vdsat] @m.x97.m1[vdseff] @m.x97.m1[isub] @m.x97.m1[id] @m.x97.m1[gm] @m.x97.m1[gds] @m.x97.m1[gmbs] @m.x98.m1[vth] @m.x98.m1[vgsteff] @m.x98.m1[vdsat] @m.x98.m1[vdseff] @m.x98.m1[isub] @m.x98.m1[id] @m.x98.m1[gm] @m.x98.m1[gds] @m.x98.m1[gmbs] @m.x99.m1[vth] @m.x99.m1[vgsteff] @m.x99.m1[vdsat] @m.x99.m1[vdseff] @m.x99.m1[isub] @m.x99.m1[id] @m.x99.m1[gm] @m.x99.m1[gds] @m.x99.m1[gmbs] @m.x100.m1[vth] @m.x100.m1[vgsteff] @m.x100.m1[vdsat] @m.x100.m1[vdseff] @m.x100.m1[isub] @m.x100.m1[id] @m.x100.m1[gm] @m.x100.m1[gds] @m.x100.m1[gmbs] @m.x101.m1[vth] @m.x101.m1[vgsteff] @m.x101.m1[vdsat] @m.x101.m1[vdseff] @m.x101.m1[isub] @m.x101.m1[id] @m.x101.m1[gm] @m.x101.m1[gds] @m.x101.m1[gmbs] @m.x102.m1[vth] @m.x102.m1[vgsteff] @m.x102.m1[vdsat] @m.x102.m1[vdseff] @m.x102.m1[isub] @m.x102.m1[id] @m.x102.m1[gm] @m.x102.m1[gds] @m.x102.m1[gmbs] @m.x103.m1[vth] @m.x103.m1[vgsteff] @m.x103.m1[vdsat] @m.x103.m1[vdseff] @m.x103.m1[isub] @m.x103.m1[id] @m.x103.m1[gm] @m.x103.m1[gds] @m.x103.m1[gmbs] @m.x104.m1[vth] @m.x104.m1[vgsteff] @m.x104.m1[vdsat] @m.x104.m1[vdseff] @m.x104.m1[isub] @m.x104.m1[id] @m.x104.m1[gm] @m.x104.m1[gds] @m.x104.m1[gmbs] @m.x105.m1[vth] @m.x105.m1[vgsteff] @m.x105.m1[vdsat] @m.x105.m1[vdseff] @m.x105.m1[isub] @m.x105.m1[id] @m.x105.m1[gm] @m.x105.m1[gds] @m.x105.m1[gmbs] @m.x106.m1[vth] @m.x106.m1[vgsteff] @m.x106.m1[vdsat] @m.x106.m1[vdseff] @m.x106.m1[isub] @m.x106.m1[id] @m.x106.m1[gm] @m.x106.m1[gds] @m.x106.m1[gmbs] @m.x107.m1[vth] @m.x107.m1[vgsteff] @m.x107.m1[vdsat] @m.x107.m1[vdseff] @m.x107.m1[isub] @m.x107.m1[id] @m.x107.m1[gm] @m.x107.m1[gds] @m.x107.m1[gmbs] @m.x108.m1[vth] @m.x108.m1[vgsteff] @m.x108.m1[vdsat] @m.x108.m1[vdseff] @m.x108.m1[isub] @m.x108.m1[id] @m.x108.m1[gm] @m.x108.m1[gds] @m.x108.m1[gmbs] @m.x109.m1[vth] @m.x109.m1[vgsteff] @m.x109.m1[vdsat] @m.x109.m1[vdseff] @m.x109.m1[isub] @m.x109.m1[id] @m.x109.m1[gm] @m.x109.m1[gds] @m.x109.m1[gmbs] @m.x110.m1[vth] @m.x110.m1[vgsteff] @m.x110.m1[vdsat] @m.x110.m1[vdseff] @m.x110.m1[isub] @m.x110.m1[id] @m.x110.m1[gm] @m.x110.m1[gds] @m.x110.m1[gmbs] @m.x111.m1[vth] @m.x111.m1[vgsteff] @m.x111.m1[vdsat] @m.x111.m1[vdseff] @m.x111.m1[isub] @m.x111.m1[id] @m.x111.m1[gm] @m.x111.m1[gds] @m.x111.m1[gmbs] @m.x112.m1[vth] @m.x112.m1[vgsteff] @m.x112.m1[vdsat] @m.x112.m1[vdseff] @m.x112.m1[isub] @m.x112.m1[id] @m.x112.m1[gm] @m.x112.m1[gds] @m.x112.m1[gmbs] @m.x113.m1[vth] @m.x113.m1[vgsteff] @m.x113.m1[vdsat] @m.x113.m1[vdseff] @m.x113.m1[isub] @m.x113.m1[id] @m.x113.m1[gm] @m.x113.m1[gds] @m.x113.m1[gmbs] @m.x114.m1[vth] @m.x114.m1[vgsteff] @m.x114.m1[vdsat] @m.x114.m1[vdseff] @m.x114.m1[isub] @m.x114.m1[id] @m.x114.m1[gm] @m.x114.m1[gds] @m.x114.m1[gmbs] @m.x115.m1[vth] @m.x115.m1[vgsteff] @m.x115.m1[vdsat] @m.x115.m1[vdseff] @m.x115.m1[isub] @m.x115.m1[id] @m.x115.m1[gm] @m.x115.m1[gds] @m.x115.m1[gmbs] @m.x116.m1[vth] @m.x116.m1[vgsteff] @m.x116.m1[vdsat] @m.x116.m1[vdseff] @m.x116.m1[isub] @m.x116.m1[id] @m.x116.m1[gm] @m.x116.m1[gds] @m.x116.m1[gmbs] @m.x117.m1[vth] @m.x117.m1[vgsteff] @m.x117.m1[vdsat] @m.x117.m1[vdseff] @m.x117.m1[isub] @m.x117.m1[id] @m.x117.m1[gm] @m.x117.m1[gds] @m.x117.m1[gmbs] @m.x118.m1[vth] @m.x118.m1[vgsteff] @m.x118.m1[vdsat] @m.x118.m1[vdseff] @m.x118.m1[isub] @m.x118.m1[id] @m.x118.m1[gm] @m.x118.m1[gds] @m.x118.m1[gmbs] @m.x119.m1[vth] @m.x119.m1[vgsteff] @m.x119.m1[vdsat] @m.x119.m1[vdseff] @m.x119.m1[isub] @m.x119.m1[id] @m.x119.m1[gm] @m.x119.m1[gds] @m.x119.m1[gmbs] @m.x120.m1[vth] @m.x120.m1[vgsteff] @m.x120.m1[vdsat] @m.x120.m1[vdseff] @m.x120.m1[isub] @m.x120.m1[id] @m.x120.m1[gm] @m.x120.m1[gds] @m.x120.m1[gmbs] @m.x121.m1[vth] @m.x121.m1[vgsteff] @m.x121.m1[vdsat] @m.x121.m1[vdseff] @m.x121.m1[isub] @m.x121.m1[id] @m.x121.m1[gm] @m.x121.m1[gds] @m.x121.m1[gmbs] @m.x122.m1[vth] @m.x122.m1[vgsteff] @m.x122.m1[vdsat] @m.x122.m1[vdseff] @m.x122.m1[isub] @m.x122.m1[id] @m.x122.m1[gm] @m.x122.m1[gds] @m.x122.m1[gmbs] @m.x123.m1[vth] @m.x123.m1[vgsteff] @m.x123.m1[vdsat] @m.x123.m1[vdseff] @m.x123.m1[isub] @m.x123.m1[id] @m.x123.m1[gm] @m.x123.m1[gds] @m.x123.m1[gmbs] @m.x124.m1[vth] @m.x124.m1[vgsteff] @m.x124.m1[vdsat] @m.x124.m1[vdseff] @m.x124.m1[isub] @m.x124.m1[id] @m.x124.m1[gm] @m.x124.m1[gds] @m.x124.m1[gmbs] @m.x125.m1[vth] @m.x125.m1[vgsteff] @m.x125.m1[vdsat] @m.x125.m1[vdseff] @m.x125.m1[isub] @m.x125.m1[id] @m.x125.m1[gm] @m.x125.m1[gds] @m.x125.m1[gmbs] @m.x126.m1[vth] @m.x126.m1[vgsteff] @m.x126.m1[vdsat] @m.x126.m1[vdseff] @m.x126.m1[isub] @m.x126.m1[id] @m.x126.m1[gm] @m.x126.m1[gds] @m.x126.m1[gmbs] @m.x127.m1[vth] @m.x127.m1[vgsteff] @m.x127.m1[vdsat] @m.x127.m1[vdseff] @m.x127.m1[isub] @m.x127.m1[id] @m.x127.m1[gm] @m.x127.m1[gds] @m.x127.m1[gmbs] @m.x128.m1[vth] @m.x128.m1[vgsteff] @m.x128.m1[vdsat] @m.x128.m1[vdseff] @m.x128.m1[isub] @m.x128.m1[id] @m.x128.m1[gm] @m.x128.m1[gds] @m.x128.m1[gmbs] @m.x129.m1[vth] @m.x129.m1[vgsteff] @m.x129.m1[vdsat] @m.x129.m1[vdseff] @m.x129.m1[isub] @m.x129.m1[id] @m.x129.m1[gm] @m.x129.m1[gds] @m.x129.m1[gmbs] @m.x130.m1[vth] @m.x130.m1[vgsteff] @m.x130.m1[vdsat] @m.x130.m1[vdseff] @m.x130.m1[isub] @m.x130.m1[id] @m.x130.m1[gm] @m.x130.m1[gds] @m.x130.m1[gmbs] @m.x131.m1[vth] @m.x131.m1[vgsteff] @m.x131.m1[vdsat] @m.x131.m1[vdseff] @m.x131.m1[isub] @m.x131.m1[id] @m.x131.m1[gm] @m.x131.m1[gds] @m.x131.m1[gmbs] @m.x132.m1[vth] @m.x132.m1[vgsteff] @m.x132.m1[vdsat] @m.x132.m1[vdseff] @m.x132.m1[isub] @m.x132.m1[id] @m.x132.m1[gm] @m.x132.m1[gds] @m.x132.m1[gmbs] @m.x133.m1[vth] @m.x133.m1[vgsteff] @m.x133.m1[vdsat] @m.x133.m1[vdseff] @m.x133.m1[isub] @m.x133.m1[id] @m.x133.m1[gm] @m.x133.m1[gds] @m.x133.m1[gmbs] @m.x134.m1[vth] @m.x134.m1[vgsteff] @m.x134.m1[vdsat] @m.x134.m1[vdseff] @m.x134.m1[isub] @m.x134.m1[id] @m.x134.m1[gm] @m.x134.m1[gds] @m.x134.m1[gmbs] @m.x135.m1[vth] @m.x135.m1[vgsteff] @m.x135.m1[vdsat] @m.x135.m1[vdseff] @m.x135.m1[isub] @m.x135.m1[id] @m.x135.m1[gm] @m.x135.m1[gds] @m.x135.m1[gmbs] @m.x136.m1[vth] @m.x136.m1[vgsteff] @m.x136.m1[vdsat] @m.x136.m1[vdseff] @m.x136.m1[isub] @m.x136.m1[id] @m.x136.m1[gm] @m.x136.m1[gds] @m.x136.m1[gmbs] @m.x137.m1[vth] @m.x137.m1[vgsteff] @m.x137.m1[vdsat] @m.x137.m1[vdseff] @m.x137.m1[isub] @m.x137.m1[id] @m.x137.m1[gm] @m.x137.m1[gds] @m.x137.m1[gmbs] @m.x138.m1[vth] @m.x138.m1[vgsteff] @m.x138.m1[vdsat] @m.x138.m1[vdseff] @m.x138.m1[isub] @m.x138.m1[id] @m.x138.m1[gm] @m.x138.m1[gds] @m.x138.m1[gmbs] @m.x139.m1[vth] @m.x139.m1[vgsteff] @m.x139.m1[vdsat] @m.x139.m1[vdseff] @m.x139.m1[isub] @m.x139.m1[id] @m.x139.m1[gm] @m.x139.m1[gds] @m.x139.m1[gmbs] @m.x140.m1[vth] @m.x140.m1[vgsteff] @m.x140.m1[vdsat] @m.x140.m1[vdseff] @m.x140.m1[isub] @m.x140.m1[id] @m.x140.m1[gm] @m.x140.m1[gds] @m.x140.m1[gmbs] @m.x141.m1[vth] @m.x141.m1[vgsteff] @m.x141.m1[vdsat] @m.x141.m1[vdseff] @m.x141.m1[isub] @m.x141.m1[id] @m.x141.m1[gm] @m.x141.m1[gds] @m.x141.m1[gmbs] @m.x142.m1[vth] @m.x142.m1[vgsteff] @m.x142.m1[vdsat] @m.x142.m1[vdseff] @m.x142.m1[isub] @m.x142.m1[id] @m.x142.m1[gm] @m.x142.m1[gds] @m.x142.m1[gmbs] @m.x143.m1[vth] @m.x143.m1[vgsteff] @m.x143.m1[vdsat] @m.x143.m1[vdseff] @m.x143.m1[isub] @m.x143.m1[id] @m.x143.m1[gm] @m.x143.m1[gds] @m.x143.m1[gmbs] @m.x145.m1[vth] @m.x145.m1[vgsteff] @m.x145.m1[vdsat] @m.x145.m1[vdseff] @m.x145.m1[isub] @m.x145.m1[id] @m.x145.m1[gm] @m.x145.m1[gds] @m.x145.m1[gmbs] @m.x146.m1[vth] @m.x146.m1[vgsteff] @m.x146.m1[vdsat] @m.x146.m1[vdseff] @m.x146.m1[isub] @m.x146.m1[id] @m.x146.m1[gm] @m.x146.m1[gds] @m.x146.m1[gmbs] @m.x147.m1[vth] @m.x147.m1[vgsteff] @m.x147.m1[vdsat] @m.x147.m1[vdseff] @m.x147.m1[isub] @m.x147.m1[id] @m.x147.m1[gm] @m.x147.m1[gds] @m.x147.m1[gmbs] @m.x148.m1[vth] @m.x148.m1[vgsteff] @m.x148.m1[vdsat] @m.x148.m1[vdseff] @m.x148.m1[isub] @m.x148.m1[id] @m.x148.m1[gm] @m.x148.m1[gds] @m.x148.m1[gmbs] @m.x149.m1[vth] @m.x149.m1[vgsteff] @m.x149.m1[vdsat] @m.x149.m1[vdseff] @m.x149.m1[isub] @m.x149.m1[id] @m.x149.m1[gm] @m.x149.m1[gds] @m.x149.m1[gmbs] @m.x150.m1[vth] @m.x150.m1[vgsteff] @m.x150.m1[vdsat] @m.x150.m1[vdseff] @m.x150.m1[isub] @m.x150.m1[id] @m.x150.m1[gm] @m.x150.m1[gds] @m.x150.m1[gmbs] @m.x151.m1[vth] @m.x151.m1[vgsteff] @m.x151.m1[vdsat] @m.x151.m1[vdseff] @m.x151.m1[isub] @m.x151.m1[id] @m.x151.m1[gm] @m.x151.m1[gds] @m.x151.m1[gmbs] @m.x152.m1[vth] @m.x152.m1[vgsteff] @m.x152.m1[vdsat] @m.x152.m1[vdseff] @m.x152.m1[isub] @m.x152.m1[id] @m.x152.m1[gm] @m.x152.m1[gds] @m.x152.m1[gmbs] @m.x153.m1[vth] @m.x153.m1[vgsteff] @m.x153.m1[vdsat] @m.x153.m1[vdseff] @m.x153.m1[isub] @m.x153.m1[id] @m.x153.m1[gm] @m.x153.m1[gds] @m.x153.m1[gmbs] @m.x154.m1[vth] @m.x154.m1[vgsteff] @m.x154.m1[vdsat] @m.x154.m1[vdseff] @m.x154.m1[isub] @m.x154.m1[id] @m.x154.m1[gm] @m.x154.m1[gds] @m.x154.m1[gmbs] @m.x155.m1[vth] @m.x155.m1[vgsteff] @m.x155.m1[vdsat] @m.x155.m1[vdseff] @m.x155.m1[isub] @m.x155.m1[id] @m.x155.m1[gm] @m.x155.m1[gds] @m.x155.m1[gmbs] @m.x156.m1[vth] @m.x156.m1[vgsteff] @m.x156.m1[vdsat] @m.x156.m1[vdseff] @m.x156.m1[isub] @m.x156.m1[id] @m.x156.m1[gm] @m.x156.m1[gds] @m.x156.m1[gmbs]
x1 d1 g1 0 b1 sky130_fd_pr__nfet_20v0_nvt
vd1 d1 0 5
vg1 g1 0 0
vb1 b1 0 0
x2 d2 g2 0 b2 sky130_fd_pr__nfet_20v0_nvt
vd2 d2 0 5
vg2 g2 0 1.666666667
vb2 b2 0 0
x3 d3 g3 0 b3 sky130_fd_pr__nfet_20v0_nvt
vd3 d3 0 5
vg3 g3 0 3.333333333
vb3 b3 0 0
x4 d4 g4 0 b4 sky130_fd_pr__nfet_20v0_nvt
vd4 d4 0 5
vg4 g4 0 5
vb4 b4 0 0
x5 d5 g5 0 b5 sky130_fd_pr__nfet_20v0_nvt
vd5 d5 0 5
vg5 g5 0 6.666666667
vb5 b5 0 0
x6 d6 g6 0 b6 sky130_fd_pr__nfet_20v0_nvt
vd6 d6 0 5
vg6 g6 0 8.333333333
vb6 b6 0 0
x7 d7 g7 0 b7 sky130_fd_pr__nfet_20v0_nvt
vd7 d7 0 5
vg7 g7 0 10
vb7 b7 0 0
x8 d8 g8 0 b8 sky130_fd_pr__nfet_20v0_nvt
vd8 d8 0 5
vg8 g8 0 11.666666667
vb8 b8 0 0
x9 d9 g9 0 b9 sky130_fd_pr__nfet_20v0_nvt
vd9 d9 0 5
vg9 g9 0 13.333333333
vb9 b9 0 0
x10 d10 g10 0 b10 sky130_fd_pr__nfet_20v0_nvt
vd10 d10 0 5
vg10 g10 0 15
vb10 b10 0 0
x11 d11 g11 0 b11 sky130_fd_pr__nfet_20v0_nvt
vd11 d11 0 5
vg11 g11 0 16.666666667
vb11 b11 0 0
x12 d12 g12 0 b12 sky130_fd_pr__nfet_20v0_nvt
vd12 d12 0 5
vg12 g12 0 18.333333333
vb12 b12 0 0
x13 d13 g13 0 b13 sky130_fd_pr__nfet_20v0_nvt
vd13 d13 0 5
vg13 g13 0 20
vb13 b13 0 0
x14 d14 g14 0 b14 sky130_fd_pr__nfet_20v0_nvt
vd14 d14 0 10
vg14 g14 0 0
vb14 b14 0 0
x15 d15 g15 0 b15 sky130_fd_pr__nfet_20v0_nvt
vd15 d15 0 10
vg15 g15 0 1.666666667
vb15 b15 0 0
x16 d16 g16 0 b16 sky130_fd_pr__nfet_20v0_nvt
vd16 d16 0 10
vg16 g16 0 3.333333333
vb16 b16 0 0
x17 d17 g17 0 b17 sky130_fd_pr__nfet_20v0_nvt
vd17 d17 0 10
vg17 g17 0 5
vb17 b17 0 0
x18 d18 g18 0 b18 sky130_fd_pr__nfet_20v0_nvt
vd18 d18 0 10
vg18 g18 0 6.666666667
vb18 b18 0 0
x19 d19 g19 0 b19 sky130_fd_pr__nfet_20v0_nvt
vd19 d19 0 10
vg19 g19 0 8.333333333
vb19 b19 0 0
x20 d20 g20 0 b20 sky130_fd_pr__nfet_20v0_nvt
vd20 d20 0 10
vg20 g20 0 10
vb20 b20 0 0
x21 d21 g21 0 b21 sky130_fd_pr__nfet_20v0_nvt
vd21 d21 0 10
vg21 g21 0 11.666666667
vb21 b21 0 0
x22 d22 g22 0 b22 sky130_fd_pr__nfet_20v0_nvt
vd22 d22 0 10
vg22 g22 0 13.333333333
vb22 b22 0 0
x23 d23 g23 0 b23 sky130_fd_pr__nfet_20v0_nvt
vd23 d23 0 10
vg23 g23 0 15
vb23 b23 0 0
x24 d24 g24 0 b24 sky130_fd_pr__nfet_20v0_nvt
vd24 d24 0 10
vg24 g24 0 16.666666667
vb24 b24 0 0
x25 d25 g25 0 b25 sky130_fd_pr__nfet_20v0_nvt
vd25 d25 0 10
vg25 g25 0 18.333333333
vb25 b25 0 0
x26 d26 g26 0 b26 sky130_fd_pr__nfet_20v0_nvt
vd26 d26 0 10
vg26 g26 0 20
vb26 b26 0 0
x27 d27 g27 0 b27 sky130_fd_pr__nfet_20v0_nvt
vd27 d27 0 15
vg27 g27 0 0
vb27 b27 0 0
x28 d28 g28 0 b28 sky130_fd_pr__nfet_20v0_nvt
vd28 d28 0 15
vg28 g28 0 1.666666667
vb28 b28 0 0
x29 d29 g29 0 b29 sky130_fd_pr__nfet_20v0_nvt
vd29 d29 0 15
vg29 g29 0 3.333333333
vb29 b29 0 0
x30 d30 g30 0 b30 sky130_fd_pr__nfet_20v0_nvt
vd30 d30 0 15
vg30 g30 0 5
vb30 b30 0 0
x31 d31 g31 0 b31 sky130_fd_pr__nfet_20v0_nvt
vd31 d31 0 15
vg31 g31 0 6.666666667
vb31 b31 0 0
x32 d32 g32 0 b32 sky130_fd_pr__nfet_20v0_nvt
vd32 d32 0 15
vg32 g32 0 8.333333333
vb32 b32 0 0
x33 d33 g33 0 b33 sky130_fd_pr__nfet_20v0_nvt
vd33 d33 0 15
vg33 g33 0 10
vb33 b33 0 0
x34 d34 g34 0 b34 sky130_fd_pr__nfet_20v0_nvt
vd34 d34 0 15
vg34 g34 0 11.666666667
vb34 b34 0 0
x35 d35 g35 0 b35 sky130_fd_pr__nfet_20v0_nvt
vd35 d35 0 15
vg35 g35 0 13.333333333
vb35 b35 0 0
x36 d36 g36 0 b36 sky130_fd_pr__nfet_20v0_nvt
vd36 d36 0 15
vg36 g36 0 15
vb36 b36 0 0
x37 d37 g37 0 b37 sky130_fd_pr__nfet_20v0_nvt
vd37 d37 0 15
vg37 g37 0 16.666666667
vb37 b37 0 0
x38 d38 g38 0 b38 sky130_fd_pr__nfet_20v0_nvt
vd38 d38 0 15
vg38 g38 0 18.333333333
vb38 b38 0 0
x39 d39 g39 0 b39 sky130_fd_pr__nfet_20v0_nvt
vd39 d39 0 15
vg39 g39 0 20
vb39 b39 0 0
x40 d40 g40 0 b40 sky130_fd_pr__nfet_20v0_nvt
vd40 d40 0 20
vg40 g40 0 0
vb40 b40 0 0
x41 d41 g41 0 b41 sky130_fd_pr__nfet_20v0_nvt
vd41 d41 0 20
vg41 g41 0 1.666666667
vb41 b41 0 0
x42 d42 g42 0 b42 sky130_fd_pr__nfet_20v0_nvt
vd42 d42 0 20
vg42 g42 0 3.333333333
vb42 b42 0 0
x43 d43 g43 0 b43 sky130_fd_pr__nfet_20v0_nvt
vd43 d43 0 20
vg43 g43 0 5
vb43 b43 0 0
x44 d44 g44 0 b44 sky130_fd_pr__nfet_20v0_nvt
vd44 d44 0 20
vg44 g44 0 6.666666667
vb44 b44 0 0
x45 d45 g45 0 b45 sky130_fd_pr__nfet_20v0_nvt
vd45 d45 0 20
vg45 g45 0 8.333333333
vb45 b45 0 0
x46 d46 g46 0 b46 sky130_fd_pr__nfet_20v0_nvt
vd46 d46 0 20
vg46 g46 0 10
vb46 b46 0 0
x47 d47 g47 0 b47 sky130_fd_pr__nfet_20v0_nvt
vd47 d47 0 20
vg47 g47 0 11.666666667
vb47 b47 0 0
x48 d48 g48 0 b48 sky130_fd_pr__nfet_20v0_nvt
vd48 d48 0 20
vg48 g48 0 13.333333333
vb48 b48 0 0
x49 d49 g49 0 b49 sky130_fd_pr__nfet_20v0_nvt
vd49 d49 0 20
vg49 g49 0 15
vb49 b49 0 0
x50 d50 g50 0 b50 sky130_fd_pr__nfet_20v0_nvt
vd50 d50 0 20
vg50 g50 0 16.666666667
vb50 b50 0 0
x51 d51 g51 0 b51 sky130_fd_pr__nfet_20v0_nvt
vd51 d51 0 20
vg51 g51 0 18.333333333
vb51 b51 0 0
x52 d52 g52 0 b52 sky130_fd_pr__nfet_20v0_nvt
vd52 d52 0 20
vg52 g52 0 20
vb52 b52 0 0
x53 d53 g53 0 b53 sky130_fd_pr__nfet_20v0_nvt
vd53 d53 0 5
vg53 g53 0 0
vb53 b53 0 -10
x54 d54 g54 0 b54 sky130_fd_pr__nfet_20v0_nvt
vd54 d54 0 5
vg54 g54 0 1.666666667
vb54 b54 0 -10
x55 d55 g55 0 b55 sky130_fd_pr__nfet_20v0_nvt
vd55 d55 0 5
vg55 g55 0 3.333333333
vb55 b55 0 -10
x56 d56 g56 0 b56 sky130_fd_pr__nfet_20v0_nvt
vd56 d56 0 5
vg56 g56 0 5
vb56 b56 0 -10
x57 d57 g57 0 b57 sky130_fd_pr__nfet_20v0_nvt
vd57 d57 0 5
vg57 g57 0 6.666666667
vb57 b57 0 -10
x58 d58 g58 0 b58 sky130_fd_pr__nfet_20v0_nvt
vd58 d58 0 5
vg58 g58 0 8.333333333
vb58 b58 0 -10
x59 d59 g59 0 b59 sky130_fd_pr__nfet_20v0_nvt
vd59 d59 0 5
vg59 g59 0 10
vb59 b59 0 -10
x60 d60 g60 0 b60 sky130_fd_pr__nfet_20v0_nvt
vd60 d60 0 5
vg60 g60 0 11.666666667
vb60 b60 0 -10
x61 d61 g61 0 b61 sky130_fd_pr__nfet_20v0_nvt
vd61 d61 0 5
vg61 g61 0 13.333333333
vb61 b61 0 -10
x62 d62 g62 0 b62 sky130_fd_pr__nfet_20v0_nvt
vd62 d62 0 5
vg62 g62 0 15
vb62 b62 0 -10
x63 d63 g63 0 b63 sky130_fd_pr__nfet_20v0_nvt
vd63 d63 0 5
vg63 g63 0 16.666666667
vb63 b63 0 -10
x64 d64 g64 0 b64 sky130_fd_pr__nfet_20v0_nvt
vd64 d64 0 5
vg64 g64 0 18.333333333
vb64 b64 0 -10
x65 d65 g65 0 b65 sky130_fd_pr__nfet_20v0_nvt
vd65 d65 0 5
vg65 g65 0 20
vb65 b65 0 -10
x66 d66 g66 0 b66 sky130_fd_pr__nfet_20v0_nvt
vd66 d66 0 10
vg66 g66 0 0
vb66 b66 0 -10
x67 d67 g67 0 b67 sky130_fd_pr__nfet_20v0_nvt
vd67 d67 0 10
vg67 g67 0 1.666666667
vb67 b67 0 -10
x68 d68 g68 0 b68 sky130_fd_pr__nfet_20v0_nvt
vd68 d68 0 10
vg68 g68 0 3.333333333
vb68 b68 0 -10
x69 d69 g69 0 b69 sky130_fd_pr__nfet_20v0_nvt
vd69 d69 0 10
vg69 g69 0 5
vb69 b69 0 -10
x70 d70 g70 0 b70 sky130_fd_pr__nfet_20v0_nvt
vd70 d70 0 10
vg70 g70 0 6.666666667
vb70 b70 0 -10
x71 d71 g71 0 b71 sky130_fd_pr__nfet_20v0_nvt
vd71 d71 0 10
vg71 g71 0 8.333333333
vb71 b71 0 -10
x72 d72 g72 0 b72 sky130_fd_pr__nfet_20v0_nvt
vd72 d72 0 10
vg72 g72 0 10
vb72 b72 0 -10
x73 d73 g73 0 b73 sky130_fd_pr__nfet_20v0_nvt
vd73 d73 0 10
vg73 g73 0 11.666666667
vb73 b73 0 -10
x74 d74 g74 0 b74 sky130_fd_pr__nfet_20v0_nvt
vd74 d74 0 10
vg74 g74 0 13.333333333
vb74 b74 0 -10
x75 d75 g75 0 b75 sky130_fd_pr__nfet_20v0_nvt
vd75 d75 0 10
vg75 g75 0 15
vb75 b75 0 -10
x76 d76 g76 0 b76 sky130_fd_pr__nfet_20v0_nvt
vd76 d76 0 10
vg76 g76 0 16.666666667
vb76 b76 0 -10
x77 d77 g77 0 b77 sky130_fd_pr__nfet_20v0_nvt
vd77 d77 0 10
vg77 g77 0 18.333333333
vb77 b77 0 -10
x78 d78 g78 0 b78 sky130_fd_pr__nfet_20v0_nvt
vd78 d78 0 10
vg78 g78 0 20
vb78 b78 0 -10
x79 d79 g79 0 b79 sky130_fd_pr__nfet_20v0_nvt
vd79 d79 0 15
vg79 g79 0 0
vb79 b79 0 -10
x80 d80 g80 0 b80 sky130_fd_pr__nfet_20v0_nvt
vd80 d80 0 15
vg80 g80 0 1.666666667
vb80 b80 0 -10
x81 d81 g81 0 b81 sky130_fd_pr__nfet_20v0_nvt
vd81 d81 0 15
vg81 g81 0 3.333333333
vb81 b81 0 -10
x82 d82 g82 0 b82 sky130_fd_pr__nfet_20v0_nvt
vd82 d82 0 15
vg82 g82 0 5
vb82 b82 0 -10
x83 d83 g83 0 b83 sky130_fd_pr__nfet_20v0_nvt
vd83 d83 0 15
vg83 g83 0 6.666666667
vb83 b83 0 -10
x84 d84 g84 0 b84 sky130_fd_pr__nfet_20v0_nvt
vd84 d84 0 15
vg84 g84 0 8.333333333
vb84 b84 0 -10
x85 d85 g85 0 b85 sky130_fd_pr__nfet_20v0_nvt
vd85 d85 0 15
vg85 g85 0 10
vb85 b85 0 -10
x86 d86 g86 0 b86 sky130_fd_pr__nfet_20v0_nvt
vd86 d86 0 15
vg86 g86 0 11.666666667
vb86 b86 0 -10
x87 d87 g87 0 b87 sky130_fd_pr__nfet_20v0_nvt
vd87 d87 0 15
vg87 g87 0 13.333333333
vb87 b87 0 -10
x88 d88 g88 0 b88 sky130_fd_pr__nfet_20v0_nvt
vd88 d88 0 15
vg88 g88 0 15
vb88 b88 0 -10
x89 d89 g89 0 b89 sky130_fd_pr__nfet_20v0_nvt
vd89 d89 0 15
vg89 g89 0 16.666666667
vb89 b89 0 -10
x90 d90 g90 0 b90 sky130_fd_pr__nfet_20v0_nvt
vd90 d90 0 15
vg90 g90 0 18.333333333
vb90 b90 0 -10
x91 d91 g91 0 b91 sky130_fd_pr__nfet_20v0_nvt
vd91 d91 0 15
vg91 g91 0 20
vb91 b91 0 -10
x92 d92 g92 0 b92 sky130_fd_pr__nfet_20v0_nvt
vd92 d92 0 20
vg92 g92 0 0
vb92 b92 0 -10
x93 d93 g93 0 b93 sky130_fd_pr__nfet_20v0_nvt
vd93 d93 0 20
vg93 g93 0 1.666666667
vb93 b93 0 -10
x94 d94 g94 0 b94 sky130_fd_pr__nfet_20v0_nvt
vd94 d94 0 20
vg94 g94 0 3.333333333
vb94 b94 0 -10
x95 d95 g95 0 b95 sky130_fd_pr__nfet_20v0_nvt
vd95 d95 0 20
vg95 g95 0 5
vb95 b95 0 -10
x96 d96 g96 0 b96 sky130_fd_pr__nfet_20v0_nvt
vd96 d96 0 20
vg96 g96 0 6.666666667
vb96 b96 0 -10
x97 d97 g97 0 b97 sky130_fd_pr__nfet_20v0_nvt
vd97 d97 0 20
vg97 g97 0 8.333333333
vb97 b97 0 -10
x98 d98 g98 0 b98 sky130_fd_pr__nfet_20v0_nvt
vd98 d98 0 20
vg98 g98 0 10
vb98 b98 0 -10
x99 d99 g99 0 b99 sky130_fd_pr__nfet_20v0_nvt
vd99 d99 0 20
vg99 g99 0 11.666666667
vb99 b99 0 -10
x100 d100 g100 0 b100 sky130_fd_pr__nfet_20v0_nvt
vd100 d100 0 20
vg100 g100 0 13.333333333
vb100 b100 0 -10
x101 d101 g101 0 b101 sky130_fd_pr__nfet_20v0_nvt
vd101 d101 0 20
vg101 g101 0 15
vb101 b101 0 -10
x102 d102 g102 0 b102 sky130_fd_pr__nfet_20v0_nvt
vd102 d102 0 20
vg102 g102 0 16.666666667
vb102 b102 0 -10
x103 d103 g103 0 b103 sky130_fd_pr__nfet_20v0_nvt
vd103 d103 0 20
vg103 g103 0 18.333333333
vb103 b103 0 -10
x104 d104 g104 0 b104 sky130_fd_pr__nfet_20v0_nvt
vd104 d104 0 20
vg104 g104 0 20
vb104 b104 0 -10
x105 d105 g105 0 b105 sky130_fd_pr__nfet_20v0_nvt
vd105 d105 0 5
vg105 g105 0 0
vb105 b105 0 -20
x106 d106 g106 0 b106 sky130_fd_pr__nfet_20v0_nvt
vd106 d106 0 5
vg106 g106 0 1.666666667
vb106 b106 0 -20
x107 d107 g107 0 b107 sky130_fd_pr__nfet_20v0_nvt
vd107 d107 0 5
vg107 g107 0 3.333333333
vb107 b107 0 -20
x108 d108 g108 0 b108 sky130_fd_pr__nfet_20v0_nvt
vd108 d108 0 5
vg108 g108 0 5
vb108 b108 0 -20
x109 d109 g109 0 b109 sky130_fd_pr__nfet_20v0_nvt
vd109 d109 0 5
vg109 g109 0 6.666666667
vb109 b109 0 -20
x110 d110 g110 0 b110 sky130_fd_pr__nfet_20v0_nvt
vd110 d110 0 5
vg110 g110 0 8.333333333
vb110 b110 0 -20
x111 d111 g111 0 b111 sky130_fd_pr__nfet_20v0_nvt
vd111 d111 0 5
vg111 g111 0 10
vb111 b111 0 -20
x112 d112 g112 0 b112 sky130_fd_pr__nfet_20v0_nvt
vd112 d112 0 5
vg112 g112 0 11.666666667
vb112 b112 0 -20
x113 d113 g113 0 b113 sky130_fd_pr__nfet_20v0_nvt
vd113 d113 0 5
vg113 g113 0 13.333333333
vb113 b113 0 -20
x114 d114 g114 0 b114 sky130_fd_pr__nfet_20v0_nvt
vd114 d114 0 5
vg114 g114 0 15
vb114 b114 0 -20
x115 d115 g115 0 b115 sky130_fd_pr__nfet_20v0_nvt
vd115 d115 0 5
vg115 g115 0 16.666666667
vb115 b115 0 -20
x116 d116 g116 0 b116 sky130_fd_pr__nfet_20v0_nvt
vd116 d116 0 5
vg116 g116 0 18.333333333
vb116 b116 0 -20
x117 d117 g117 0 b117 sky130_fd_pr__nfet_20v0_nvt
vd117 d117 0 5
vg117 g117 0 20
vb117 b117 0 -20
x118 d118 g118 0 b118 sky130_fd_pr__nfet_20v0_nvt
vd118 d118 0 10
vg118 g118 0 0
vb118 b118 0 -20
x119 d119 g119 0 b119 sky130_fd_pr__nfet_20v0_nvt
vd119 d119 0 10
vg119 g119 0 1.666666667
vb119 b119 0 -20
x120 d120 g120 0 b120 sky130_fd_pr__nfet_20v0_nvt
vd120 d120 0 10
vg120 g120 0 3.333333333
vb120 b120 0 -20
x121 d121 g121 0 b121 sky130_fd_pr__nfet_20v0_nvt
vd121 d121 0 10
vg121 g121 0 5
vb121 b121 0 -20
x122 d122 g122 0 b122 sky130_fd_pr__nfet_20v0_nvt
vd122 d122 0 10
vg122 g122 0 6.666666667
vb122 b122 0 -20
x123 d123 g123 0 b123 sky130_fd_pr__nfet_20v0_nvt
vd123 d123 0 10
vg123 g123 0 8.333333333
vb123 b123 0 -20
x124 d124 g124 0 b124 sky130_fd_pr__nfet_20v0_nvt
vd124 d124 0 10
vg124 g124 0 10
vb124 b124 0 -20
x125 d125 g125 0 b125 sky130_fd_pr__nfet_20v0_nvt
vd125 d125 0 10
vg125 g125 0 11.666666667
vb125 b125 0 -20
x126 d126 g126 0 b126 sky130_fd_pr__nfet_20v0_nvt
vd126 d126 0 10
vg126 g126 0 13.333333333
vb126 b126 0 -20
x127 d127 g127 0 b127 sky130_fd_pr__nfet_20v0_nvt
vd127 d127 0 10
vg127 g127 0 15
vb127 b127 0 -20
x128 d128 g128 0 b128 sky130_fd_pr__nfet_20v0_nvt
vd128 d128 0 10
vg128 g128 0 16.666666667
vb128 b128 0 -20
x129 d129 g129 0 b129 sky130_fd_pr__nfet_20v0_nvt
vd129 d129 0 10
vg129 g129 0 18.333333333
vb129 b129 0 -20
x130 d130 g130 0 b130 sky130_fd_pr__nfet_20v0_nvt
vd130 d130 0 10
vg130 g130 0 20
vb130 b130 0 -20
x131 d131 g131 0 b131 sky130_fd_pr__nfet_20v0_nvt
vd131 d131 0 15
vg131 g131 0 0
vb131 b131 0 -20
x132 d132 g132 0 b132 sky130_fd_pr__nfet_20v0_nvt
vd132 d132 0 15
vg132 g132 0 1.666666667
vb132 b132 0 -20
x133 d133 g133 0 b133 sky130_fd_pr__nfet_20v0_nvt
vd133 d133 0 15
vg133 g133 0 3.333333333
vb133 b133 0 -20
x134 d134 g134 0 b134 sky130_fd_pr__nfet_20v0_nvt
vd134 d134 0 15
vg134 g134 0 5
vb134 b134 0 -20
x135 d135 g135 0 b135 sky130_fd_pr__nfet_20v0_nvt
vd135 d135 0 15
vg135 g135 0 6.666666667
vb135 b135 0 -20
x136 d136 g136 0 b136 sky130_fd_pr__nfet_20v0_nvt
vd136 d136 0 15
vg136 g136 0 8.333333333
vb136 b136 0 -20
x137 d137 g137 0 b137 sky130_fd_pr__nfet_20v0_nvt
vd137 d137 0 15
vg137 g137 0 10
vb137 b137 0 -20
x138 d138 g138 0 b138 sky130_fd_pr__nfet_20v0_nvt
vd138 d138 0 15
vg138 g138 0 11.666666667
vb138 b138 0 -20
x139 d139 g139 0 b139 sky130_fd_pr__nfet_20v0_nvt
vd139 d139 0 15
vg139 g139 0 13.333333333
vb139 b139 0 -20
x140 d140 g140 0 b140 sky130_fd_pr__nfet_20v0_nvt
vd140 d140 0 15
vg140 g140 0 15
vb140 b140 0 -20
x141 d141 g141 0 b141 sky130_fd_pr__nfet_20v0_nvt
vd141 d141 0 15
vg141 g141 0 16.666666667
vb141 b141 0 -20
x142 d142 g142 0 b142 sky130_fd_pr__nfet_20v0_nvt
vd142 d142 0 15
vg142 g142 0 18.333333333
vb142 b142 0 -20
x143 d143 g143 0 b143 sky130_fd_pr__nfet_20v0_nvt
vd143 d143 0 15
vg143 g143 0 20
vb143 b143 0 -20
x145 d145 g145 0 b145 sky130_fd_pr__nfet_20v0_nvt
vd145 d145 0 20
vg145 g145 0 1.666666667
vb145 b145 0 -20
x146 d146 g146 0 b146 sky130_fd_pr__nfet_20v0_nvt
vd146 d146 0 20
vg146 g146 0 3.333333333
vb146 b146 0 -20
x147 d147 g147 0 b147 sky130_fd_pr__nfet_20v0_nvt
vd147 d147 0 20
vg147 g147 0 5
vb147 b147 0 -20
x148 d148 g148 0 b148 sky130_fd_pr__nfet_20v0_nvt
vd148 d148 0 20
vg148 g148 0 6.666666667
vb148 b148 0 -20
x149 d149 g149 0 b149 sky130_fd_pr__nfet_20v0_nvt
vd149 d149 0 20
vg149 g149 0 8.333333333
vb149 b149 0 -20
x150 d150 g150 0 b150 sky130_fd_pr__nfet_20v0_nvt
vd150 d150 0 20
vg150 g150 0 10
vb150 b150 0 -20
x151 d151 g151 0 b151 sky130_fd_pr__nfet_20v0_nvt
vd151 d151 0 20
vg151 g151 0 11.666666667
vb151 b151 0 -20
x152 d152 g152 0 b152 sky130_fd_pr__nfet_20v0_nvt
vd152 d152 0 20
vg152 g152 0 13.333333333
vb152 b152 0 -20
x153 d153 g153 0 b153 sky130_fd_pr__nfet_20v0_nvt
vd153 d153 0 20
vg153 g153 0 15
vb153 b153 0 -20
x154 d154 g154 0 b154 sky130_fd_pr__nfet_20v0_nvt
vd154 d154 0 20
vg154 g154 0 16.666666667
vb154 b154 0 -20
x155 d155 g155 0 b155 sky130_fd_pr__nfet_20v0_nvt
vd155 d155 0 20
vg155 g155 0 18.333333333
vb155 b155 0 -20
x156 d156 g156 0 b156 sky130_fd_pr__nfet_20v0_nvt
vd156 d156 0 20
vg156 g156 0 20
vb156 b156 0 -20
