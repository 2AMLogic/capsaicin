* The pinned sky130 `nfet_20v0_nvt` device at the `tt` corner and 27 C: the default
* grid of docs/models.md at the default geometry of the `device-oracle` catalogue,
* its fixed size. The grid follows the nominal supply of the device, 20 V, and its
* polarity: the gate in 13 steps from 0 V to the supply, the drain in
* 4 steps from a quarter of the supply to the supply; the step of 0 V is left out, since
* behind the resistance the oracle's drain is a node its solve converges, and there
* `vdseff`, `id` and `gm` are that solve's residual, not a model value; the body takes
* 2 steps from 0 V to the reverse bias of half the supply; the body outermost, then the drain, then the gate;
* 104 instances.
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
.temp 27
* observe: @m.x1.m1[vth] @m.x1.m1[vgsteff] @m.x1.m1[vdsat] @m.x1.m1[vdseff] @m.x1.m1[isub] @m.x1.m1[id] @m.x1.m1[gm] @m.x1.m1[gds] @m.x1.m1[gmbs] @m.x2.m1[vth] @m.x2.m1[vgsteff] @m.x2.m1[vdsat] @m.x2.m1[vdseff] @m.x2.m1[isub] @m.x2.m1[id] @m.x2.m1[gm] @m.x2.m1[gds] @m.x2.m1[gmbs] @m.x3.m1[vth] @m.x3.m1[vgsteff] @m.x3.m1[vdsat] @m.x3.m1[vdseff] @m.x3.m1[isub] @m.x3.m1[id] @m.x3.m1[gm] @m.x3.m1[gds] @m.x3.m1[gmbs] @m.x4.m1[vth] @m.x4.m1[vgsteff] @m.x4.m1[vdsat] @m.x4.m1[vdseff] @m.x4.m1[isub] @m.x4.m1[id] @m.x4.m1[gm] @m.x4.m1[gds] @m.x4.m1[gmbs] @m.x5.m1[vth] @m.x5.m1[vgsteff] @m.x5.m1[vdsat] @m.x5.m1[vdseff] @m.x5.m1[isub] @m.x5.m1[id] @m.x5.m1[gm] @m.x5.m1[gds] @m.x5.m1[gmbs] @m.x6.m1[vth] @m.x6.m1[vgsteff] @m.x6.m1[vdsat] @m.x6.m1[vdseff] @m.x6.m1[isub] @m.x6.m1[id] @m.x6.m1[gm] @m.x6.m1[gds] @m.x6.m1[gmbs] @m.x7.m1[vth] @m.x7.m1[vgsteff] @m.x7.m1[vdsat] @m.x7.m1[vdseff] @m.x7.m1[isub] @m.x7.m1[id] @m.x7.m1[gm] @m.x7.m1[gds] @m.x7.m1[gmbs] @m.x8.m1[vth] @m.x8.m1[vgsteff] @m.x8.m1[vdsat] @m.x8.m1[vdseff] @m.x8.m1[isub] @m.x8.m1[id] @m.x8.m1[gm] @m.x8.m1[gds] @m.x8.m1[gmbs] @m.x9.m1[vth] @m.x9.m1[vgsteff] @m.x9.m1[vdsat] @m.x9.m1[vdseff] @m.x9.m1[isub] @m.x9.m1[id] @m.x9.m1[gm] @m.x9.m1[gds] @m.x9.m1[gmbs] @m.x10.m1[vth] @m.x10.m1[vgsteff] @m.x10.m1[vdsat] @m.x10.m1[vdseff] @m.x10.m1[isub] @m.x10.m1[id] @m.x10.m1[gm] @m.x10.m1[gds] @m.x10.m1[gmbs] @m.x11.m1[vth] @m.x11.m1[vgsteff] @m.x11.m1[vdsat] @m.x11.m1[vdseff] @m.x11.m1[isub] @m.x11.m1[id] @m.x11.m1[gm] @m.x11.m1[gds] @m.x11.m1[gmbs] @m.x12.m1[vth] @m.x12.m1[vgsteff] @m.x12.m1[vdsat] @m.x12.m1[vdseff] @m.x12.m1[isub] @m.x12.m1[id] @m.x12.m1[gm] @m.x12.m1[gds] @m.x12.m1[gmbs] @m.x13.m1[vth] @m.x13.m1[vgsteff] @m.x13.m1[vdsat] @m.x13.m1[vdseff] @m.x13.m1[isub] @m.x13.m1[id] @m.x13.m1[gm] @m.x13.m1[gds] @m.x13.m1[gmbs] @m.x14.m1[vth] @m.x14.m1[vgsteff] @m.x14.m1[vdsat] @m.x14.m1[vdseff] @m.x14.m1[isub] @m.x14.m1[id] @m.x14.m1[gm] @m.x14.m1[gds] @m.x14.m1[gmbs] @m.x15.m1[vth] @m.x15.m1[vgsteff] @m.x15.m1[vdsat] @m.x15.m1[vdseff] @m.x15.m1[isub] @m.x15.m1[id] @m.x15.m1[gm] @m.x15.m1[gds] @m.x15.m1[gmbs] @m.x16.m1[vth] @m.x16.m1[vgsteff] @m.x16.m1[vdsat] @m.x16.m1[vdseff] @m.x16.m1[isub] @m.x16.m1[id] @m.x16.m1[gm] @m.x16.m1[gds] @m.x16.m1[gmbs] @m.x17.m1[vth] @m.x17.m1[vgsteff] @m.x17.m1[vdsat] @m.x17.m1[vdseff] @m.x17.m1[isub] @m.x17.m1[id] @m.x17.m1[gm] @m.x17.m1[gds] @m.x17.m1[gmbs] @m.x18.m1[vth] @m.x18.m1[vgsteff] @m.x18.m1[vdsat] @m.x18.m1[vdseff] @m.x18.m1[isub] @m.x18.m1[id] @m.x18.m1[gm] @m.x18.m1[gds] @m.x18.m1[gmbs] @m.x19.m1[vth] @m.x19.m1[vgsteff] @m.x19.m1[vdsat] @m.x19.m1[vdseff] @m.x19.m1[isub] @m.x19.m1[id] @m.x19.m1[gm] @m.x19.m1[gds] @m.x19.m1[gmbs] @m.x20.m1[vth] @m.x20.m1[vgsteff] @m.x20.m1[vdsat] @m.x20.m1[vdseff] @m.x20.m1[isub] @m.x20.m1[id] @m.x20.m1[gm] @m.x20.m1[gds] @m.x20.m1[gmbs] @m.x21.m1[vth] @m.x21.m1[vgsteff] @m.x21.m1[vdsat] @m.x21.m1[vdseff] @m.x21.m1[isub] @m.x21.m1[id] @m.x21.m1[gm] @m.x21.m1[gds] @m.x21.m1[gmbs] @m.x22.m1[vth] @m.x22.m1[vgsteff] @m.x22.m1[vdsat] @m.x22.m1[vdseff] @m.x22.m1[isub] @m.x22.m1[id] @m.x22.m1[gm] @m.x22.m1[gds] @m.x22.m1[gmbs] @m.x23.m1[vth] @m.x23.m1[vgsteff] @m.x23.m1[vdsat] @m.x23.m1[vdseff] @m.x23.m1[isub] @m.x23.m1[id] @m.x23.m1[gm] @m.x23.m1[gds] @m.x23.m1[gmbs] @m.x24.m1[vth] @m.x24.m1[vgsteff] @m.x24.m1[vdsat] @m.x24.m1[vdseff] @m.x24.m1[isub] @m.x24.m1[id] @m.x24.m1[gm] @m.x24.m1[gds] @m.x24.m1[gmbs] @m.x25.m1[vth] @m.x25.m1[vgsteff] @m.x25.m1[vdsat] @m.x25.m1[vdseff] @m.x25.m1[isub] @m.x25.m1[id] @m.x25.m1[gm] @m.x25.m1[gds] @m.x25.m1[gmbs] @m.x26.m1[vth] @m.x26.m1[vgsteff] @m.x26.m1[vdsat] @m.x26.m1[vdseff] @m.x26.m1[isub] @m.x26.m1[id] @m.x26.m1[gm] @m.x26.m1[gds] @m.x26.m1[gmbs] @m.x27.m1[vth] @m.x27.m1[vgsteff] @m.x27.m1[vdsat] @m.x27.m1[vdseff] @m.x27.m1[isub] @m.x27.m1[id] @m.x27.m1[gm] @m.x27.m1[gds] @m.x27.m1[gmbs] @m.x28.m1[vth] @m.x28.m1[vgsteff] @m.x28.m1[vdsat] @m.x28.m1[vdseff] @m.x28.m1[isub] @m.x28.m1[id] @m.x28.m1[gm] @m.x28.m1[gds] @m.x28.m1[gmbs] @m.x29.m1[vth] @m.x29.m1[vgsteff] @m.x29.m1[vdsat] @m.x29.m1[vdseff] @m.x29.m1[isub] @m.x29.m1[id] @m.x29.m1[gm] @m.x29.m1[gds] @m.x29.m1[gmbs] @m.x30.m1[vth] @m.x30.m1[vgsteff] @m.x30.m1[vdsat] @m.x30.m1[vdseff] @m.x30.m1[isub] @m.x30.m1[id] @m.x30.m1[gm] @m.x30.m1[gds] @m.x30.m1[gmbs] @m.x31.m1[vth] @m.x31.m1[vgsteff] @m.x31.m1[vdsat] @m.x31.m1[vdseff] @m.x31.m1[isub] @m.x31.m1[id] @m.x31.m1[gm] @m.x31.m1[gds] @m.x31.m1[gmbs] @m.x32.m1[vth] @m.x32.m1[vgsteff] @m.x32.m1[vdsat] @m.x32.m1[vdseff] @m.x32.m1[isub] @m.x32.m1[id] @m.x32.m1[gm] @m.x32.m1[gds] @m.x32.m1[gmbs] @m.x33.m1[vth] @m.x33.m1[vgsteff] @m.x33.m1[vdsat] @m.x33.m1[vdseff] @m.x33.m1[isub] @m.x33.m1[id] @m.x33.m1[gm] @m.x33.m1[gds] @m.x33.m1[gmbs] @m.x34.m1[vth] @m.x34.m1[vgsteff] @m.x34.m1[vdsat] @m.x34.m1[vdseff] @m.x34.m1[isub] @m.x34.m1[id] @m.x34.m1[gm] @m.x34.m1[gds] @m.x34.m1[gmbs] @m.x35.m1[vth] @m.x35.m1[vgsteff] @m.x35.m1[vdsat] @m.x35.m1[vdseff] @m.x35.m1[isub] @m.x35.m1[id] @m.x35.m1[gm] @m.x35.m1[gds] @m.x35.m1[gmbs] @m.x36.m1[vth] @m.x36.m1[vgsteff] @m.x36.m1[vdsat] @m.x36.m1[vdseff] @m.x36.m1[isub] @m.x36.m1[id] @m.x36.m1[gm] @m.x36.m1[gds] @m.x36.m1[gmbs] @m.x37.m1[vth] @m.x37.m1[vgsteff] @m.x37.m1[vdsat] @m.x37.m1[vdseff] @m.x37.m1[isub] @m.x37.m1[id] @m.x37.m1[gm] @m.x37.m1[gds] @m.x37.m1[gmbs] @m.x38.m1[vth] @m.x38.m1[vgsteff] @m.x38.m1[vdsat] @m.x38.m1[vdseff] @m.x38.m1[isub] @m.x38.m1[id] @m.x38.m1[gm] @m.x38.m1[gds] @m.x38.m1[gmbs] @m.x39.m1[vth] @m.x39.m1[vgsteff] @m.x39.m1[vdsat] @m.x39.m1[vdseff] @m.x39.m1[isub] @m.x39.m1[id] @m.x39.m1[gm] @m.x39.m1[gds] @m.x39.m1[gmbs] @m.x40.m1[vth] @m.x40.m1[vgsteff] @m.x40.m1[vdsat] @m.x40.m1[vdseff] @m.x40.m1[isub] @m.x40.m1[id] @m.x40.m1[gm] @m.x40.m1[gds] @m.x40.m1[gmbs] @m.x41.m1[vth] @m.x41.m1[vgsteff] @m.x41.m1[vdsat] @m.x41.m1[vdseff] @m.x41.m1[isub] @m.x41.m1[id] @m.x41.m1[gm] @m.x41.m1[gds] @m.x41.m1[gmbs] @m.x42.m1[vth] @m.x42.m1[vgsteff] @m.x42.m1[vdsat] @m.x42.m1[vdseff] @m.x42.m1[isub] @m.x42.m1[id] @m.x42.m1[gm] @m.x42.m1[gds] @m.x42.m1[gmbs] @m.x43.m1[vth] @m.x43.m1[vgsteff] @m.x43.m1[vdsat] @m.x43.m1[vdseff] @m.x43.m1[isub] @m.x43.m1[id] @m.x43.m1[gm] @m.x43.m1[gds] @m.x43.m1[gmbs] @m.x44.m1[vth] @m.x44.m1[vgsteff] @m.x44.m1[vdsat] @m.x44.m1[vdseff] @m.x44.m1[isub] @m.x44.m1[id] @m.x44.m1[gm] @m.x44.m1[gds] @m.x44.m1[gmbs] @m.x45.m1[vth] @m.x45.m1[vgsteff] @m.x45.m1[vdsat] @m.x45.m1[vdseff] @m.x45.m1[isub] @m.x45.m1[id] @m.x45.m1[gm] @m.x45.m1[gds] @m.x45.m1[gmbs] @m.x46.m1[vth] @m.x46.m1[vgsteff] @m.x46.m1[vdsat] @m.x46.m1[vdseff] @m.x46.m1[isub] @m.x46.m1[id] @m.x46.m1[gm] @m.x46.m1[gds] @m.x46.m1[gmbs] @m.x47.m1[vth] @m.x47.m1[vgsteff] @m.x47.m1[vdsat] @m.x47.m1[vdseff] @m.x47.m1[isub] @m.x47.m1[id] @m.x47.m1[gm] @m.x47.m1[gds] @m.x47.m1[gmbs] @m.x48.m1[vth] @m.x48.m1[vgsteff] @m.x48.m1[vdsat] @m.x48.m1[vdseff] @m.x48.m1[isub] @m.x48.m1[id] @m.x48.m1[gm] @m.x48.m1[gds] @m.x48.m1[gmbs] @m.x49.m1[vth] @m.x49.m1[vgsteff] @m.x49.m1[vdsat] @m.x49.m1[vdseff] @m.x49.m1[isub] @m.x49.m1[id] @m.x49.m1[gm] @m.x49.m1[gds] @m.x49.m1[gmbs] @m.x50.m1[vth] @m.x50.m1[vgsteff] @m.x50.m1[vdsat] @m.x50.m1[vdseff] @m.x50.m1[isub] @m.x50.m1[id] @m.x50.m1[gm] @m.x50.m1[gds] @m.x50.m1[gmbs] @m.x51.m1[vth] @m.x51.m1[vgsteff] @m.x51.m1[vdsat] @m.x51.m1[vdseff] @m.x51.m1[isub] @m.x51.m1[id] @m.x51.m1[gm] @m.x51.m1[gds] @m.x51.m1[gmbs] @m.x52.m1[vth] @m.x52.m1[vgsteff] @m.x52.m1[vdsat] @m.x52.m1[vdseff] @m.x52.m1[isub] @m.x52.m1[id] @m.x52.m1[gm] @m.x52.m1[gds] @m.x52.m1[gmbs] @m.x53.m1[vth] @m.x53.m1[vgsteff] @m.x53.m1[vdsat] @m.x53.m1[vdseff] @m.x53.m1[isub] @m.x53.m1[id] @m.x53.m1[gm] @m.x53.m1[gds] @m.x53.m1[gmbs] @m.x54.m1[vth] @m.x54.m1[vgsteff] @m.x54.m1[vdsat] @m.x54.m1[vdseff] @m.x54.m1[isub] @m.x54.m1[id] @m.x54.m1[gm] @m.x54.m1[gds] @m.x54.m1[gmbs] @m.x55.m1[vth] @m.x55.m1[vgsteff] @m.x55.m1[vdsat] @m.x55.m1[vdseff] @m.x55.m1[isub] @m.x55.m1[id] @m.x55.m1[gm] @m.x55.m1[gds] @m.x55.m1[gmbs] @m.x56.m1[vth] @m.x56.m1[vgsteff] @m.x56.m1[vdsat] @m.x56.m1[vdseff] @m.x56.m1[isub] @m.x56.m1[id] @m.x56.m1[gm] @m.x56.m1[gds] @m.x56.m1[gmbs] @m.x57.m1[vth] @m.x57.m1[vgsteff] @m.x57.m1[vdsat] @m.x57.m1[vdseff] @m.x57.m1[isub] @m.x57.m1[id] @m.x57.m1[gm] @m.x57.m1[gds] @m.x57.m1[gmbs] @m.x58.m1[vth] @m.x58.m1[vgsteff] @m.x58.m1[vdsat] @m.x58.m1[vdseff] @m.x58.m1[isub] @m.x58.m1[id] @m.x58.m1[gm] @m.x58.m1[gds] @m.x58.m1[gmbs] @m.x59.m1[vth] @m.x59.m1[vgsteff] @m.x59.m1[vdsat] @m.x59.m1[vdseff] @m.x59.m1[isub] @m.x59.m1[id] @m.x59.m1[gm] @m.x59.m1[gds] @m.x59.m1[gmbs] @m.x60.m1[vth] @m.x60.m1[vgsteff] @m.x60.m1[vdsat] @m.x60.m1[vdseff] @m.x60.m1[isub] @m.x60.m1[id] @m.x60.m1[gm] @m.x60.m1[gds] @m.x60.m1[gmbs] @m.x61.m1[vth] @m.x61.m1[vgsteff] @m.x61.m1[vdsat] @m.x61.m1[vdseff] @m.x61.m1[isub] @m.x61.m1[id] @m.x61.m1[gm] @m.x61.m1[gds] @m.x61.m1[gmbs] @m.x62.m1[vth] @m.x62.m1[vgsteff] @m.x62.m1[vdsat] @m.x62.m1[vdseff] @m.x62.m1[isub] @m.x62.m1[id] @m.x62.m1[gm] @m.x62.m1[gds] @m.x62.m1[gmbs] @m.x63.m1[vth] @m.x63.m1[vgsteff] @m.x63.m1[vdsat] @m.x63.m1[vdseff] @m.x63.m1[isub] @m.x63.m1[id] @m.x63.m1[gm] @m.x63.m1[gds] @m.x63.m1[gmbs] @m.x64.m1[vth] @m.x64.m1[vgsteff] @m.x64.m1[vdsat] @m.x64.m1[vdseff] @m.x64.m1[isub] @m.x64.m1[id] @m.x64.m1[gm] @m.x64.m1[gds] @m.x64.m1[gmbs] @m.x65.m1[vth] @m.x65.m1[vgsteff] @m.x65.m1[vdsat] @m.x65.m1[vdseff] @m.x65.m1[isub] @m.x65.m1[id] @m.x65.m1[gm] @m.x65.m1[gds] @m.x65.m1[gmbs] @m.x66.m1[vth] @m.x66.m1[vgsteff] @m.x66.m1[vdsat] @m.x66.m1[vdseff] @m.x66.m1[isub] @m.x66.m1[id] @m.x66.m1[gm] @m.x66.m1[gds] @m.x66.m1[gmbs] @m.x67.m1[vth] @m.x67.m1[vgsteff] @m.x67.m1[vdsat] @m.x67.m1[vdseff] @m.x67.m1[isub] @m.x67.m1[id] @m.x67.m1[gm] @m.x67.m1[gds] @m.x67.m1[gmbs] @m.x68.m1[vth] @m.x68.m1[vgsteff] @m.x68.m1[vdsat] @m.x68.m1[vdseff] @m.x68.m1[isub] @m.x68.m1[id] @m.x68.m1[gm] @m.x68.m1[gds] @m.x68.m1[gmbs] @m.x69.m1[vth] @m.x69.m1[vgsteff] @m.x69.m1[vdsat] @m.x69.m1[vdseff] @m.x69.m1[isub] @m.x69.m1[id] @m.x69.m1[gm] @m.x69.m1[gds] @m.x69.m1[gmbs] @m.x70.m1[vth] @m.x70.m1[vgsteff] @m.x70.m1[vdsat] @m.x70.m1[vdseff] @m.x70.m1[isub] @m.x70.m1[id] @m.x70.m1[gm] @m.x70.m1[gds] @m.x70.m1[gmbs] @m.x71.m1[vth] @m.x71.m1[vgsteff] @m.x71.m1[vdsat] @m.x71.m1[vdseff] @m.x71.m1[isub] @m.x71.m1[id] @m.x71.m1[gm] @m.x71.m1[gds] @m.x71.m1[gmbs] @m.x72.m1[vth] @m.x72.m1[vgsteff] @m.x72.m1[vdsat] @m.x72.m1[vdseff] @m.x72.m1[isub] @m.x72.m1[id] @m.x72.m1[gm] @m.x72.m1[gds] @m.x72.m1[gmbs] @m.x73.m1[vth] @m.x73.m1[vgsteff] @m.x73.m1[vdsat] @m.x73.m1[vdseff] @m.x73.m1[isub] @m.x73.m1[id] @m.x73.m1[gm] @m.x73.m1[gds] @m.x73.m1[gmbs] @m.x74.m1[vth] @m.x74.m1[vgsteff] @m.x74.m1[vdsat] @m.x74.m1[vdseff] @m.x74.m1[isub] @m.x74.m1[id] @m.x74.m1[gm] @m.x74.m1[gds] @m.x74.m1[gmbs] @m.x75.m1[vth] @m.x75.m1[vgsteff] @m.x75.m1[vdsat] @m.x75.m1[vdseff] @m.x75.m1[isub] @m.x75.m1[id] @m.x75.m1[gm] @m.x75.m1[gds] @m.x75.m1[gmbs] @m.x76.m1[vth] @m.x76.m1[vgsteff] @m.x76.m1[vdsat] @m.x76.m1[vdseff] @m.x76.m1[isub] @m.x76.m1[id] @m.x76.m1[gm] @m.x76.m1[gds] @m.x76.m1[gmbs] @m.x77.m1[vth] @m.x77.m1[vgsteff] @m.x77.m1[vdsat] @m.x77.m1[vdseff] @m.x77.m1[isub] @m.x77.m1[id] @m.x77.m1[gm] @m.x77.m1[gds] @m.x77.m1[gmbs] @m.x78.m1[vth] @m.x78.m1[vgsteff] @m.x78.m1[vdsat] @m.x78.m1[vdseff] @m.x78.m1[isub] @m.x78.m1[id] @m.x78.m1[gm] @m.x78.m1[gds] @m.x78.m1[gmbs] @m.x79.m1[vth] @m.x79.m1[vgsteff] @m.x79.m1[vdsat] @m.x79.m1[vdseff] @m.x79.m1[isub] @m.x79.m1[id] @m.x79.m1[gm] @m.x79.m1[gds] @m.x79.m1[gmbs] @m.x80.m1[vth] @m.x80.m1[vgsteff] @m.x80.m1[vdsat] @m.x80.m1[vdseff] @m.x80.m1[isub] @m.x80.m1[id] @m.x80.m1[gm] @m.x80.m1[gds] @m.x80.m1[gmbs] @m.x81.m1[vth] @m.x81.m1[vgsteff] @m.x81.m1[vdsat] @m.x81.m1[vdseff] @m.x81.m1[isub] @m.x81.m1[id] @m.x81.m1[gm] @m.x81.m1[gds] @m.x81.m1[gmbs] @m.x82.m1[vth] @m.x82.m1[vgsteff] @m.x82.m1[vdsat] @m.x82.m1[vdseff] @m.x82.m1[isub] @m.x82.m1[id] @m.x82.m1[gm] @m.x82.m1[gds] @m.x82.m1[gmbs] @m.x83.m1[vth] @m.x83.m1[vgsteff] @m.x83.m1[vdsat] @m.x83.m1[vdseff] @m.x83.m1[isub] @m.x83.m1[id] @m.x83.m1[gm] @m.x83.m1[gds] @m.x83.m1[gmbs] @m.x84.m1[vth] @m.x84.m1[vgsteff] @m.x84.m1[vdsat] @m.x84.m1[vdseff] @m.x84.m1[isub] @m.x84.m1[id] @m.x84.m1[gm] @m.x84.m1[gds] @m.x84.m1[gmbs] @m.x85.m1[vth] @m.x85.m1[vgsteff] @m.x85.m1[vdsat] @m.x85.m1[vdseff] @m.x85.m1[isub] @m.x85.m1[id] @m.x85.m1[gm] @m.x85.m1[gds] @m.x85.m1[gmbs] @m.x86.m1[vth] @m.x86.m1[vgsteff] @m.x86.m1[vdsat] @m.x86.m1[vdseff] @m.x86.m1[isub] @m.x86.m1[id] @m.x86.m1[gm] @m.x86.m1[gds] @m.x86.m1[gmbs] @m.x87.m1[vth] @m.x87.m1[vgsteff] @m.x87.m1[vdsat] @m.x87.m1[vdseff] @m.x87.m1[isub] @m.x87.m1[id] @m.x87.m1[gm] @m.x87.m1[gds] @m.x87.m1[gmbs] @m.x88.m1[vth] @m.x88.m1[vgsteff] @m.x88.m1[vdsat] @m.x88.m1[vdseff] @m.x88.m1[isub] @m.x88.m1[id] @m.x88.m1[gm] @m.x88.m1[gds] @m.x88.m1[gmbs] @m.x89.m1[vth] @m.x89.m1[vgsteff] @m.x89.m1[vdsat] @m.x89.m1[vdseff] @m.x89.m1[isub] @m.x89.m1[id] @m.x89.m1[gm] @m.x89.m1[gds] @m.x89.m1[gmbs] @m.x90.m1[vth] @m.x90.m1[vgsteff] @m.x90.m1[vdsat] @m.x90.m1[vdseff] @m.x90.m1[isub] @m.x90.m1[id] @m.x90.m1[gm] @m.x90.m1[gds] @m.x90.m1[gmbs] @m.x91.m1[vth] @m.x91.m1[vgsteff] @m.x91.m1[vdsat] @m.x91.m1[vdseff] @m.x91.m1[isub] @m.x91.m1[id] @m.x91.m1[gm] @m.x91.m1[gds] @m.x91.m1[gmbs] @m.x92.m1[vth] @m.x92.m1[vgsteff] @m.x92.m1[vdsat] @m.x92.m1[vdseff] @m.x92.m1[isub] @m.x92.m1[id] @m.x92.m1[gm] @m.x92.m1[gds] @m.x92.m1[gmbs] @m.x93.m1[vth] @m.x93.m1[vgsteff] @m.x93.m1[vdsat] @m.x93.m1[vdseff] @m.x93.m1[isub] @m.x93.m1[id] @m.x93.m1[gm] @m.x93.m1[gds] @m.x93.m1[gmbs] @m.x94.m1[vth] @m.x94.m1[vgsteff] @m.x94.m1[vdsat] @m.x94.m1[vdseff] @m.x94.m1[isub] @m.x94.m1[id] @m.x94.m1[gm] @m.x94.m1[gds] @m.x94.m1[gmbs] @m.x95.m1[vth] @m.x95.m1[vgsteff] @m.x95.m1[vdsat] @m.x95.m1[vdseff] @m.x95.m1[isub] @m.x95.m1[id] @m.x95.m1[gm] @m.x95.m1[gds] @m.x95.m1[gmbs] @m.x96.m1[vth] @m.x96.m1[vgsteff] @m.x96.m1[vdsat] @m.x96.m1[vdseff] @m.x96.m1[isub] @m.x96.m1[id] @m.x96.m1[gm] @m.x96.m1[gds] @m.x96.m1[gmbs] @m.x97.m1[vth] @m.x97.m1[vgsteff] @m.x97.m1[vdsat] @m.x97.m1[vdseff] @m.x97.m1[isub] @m.x97.m1[id] @m.x97.m1[gm] @m.x97.m1[gds] @m.x97.m1[gmbs] @m.x98.m1[vth] @m.x98.m1[vgsteff] @m.x98.m1[vdsat] @m.x98.m1[vdseff] @m.x98.m1[isub] @m.x98.m1[id] @m.x98.m1[gm] @m.x98.m1[gds] @m.x98.m1[gmbs] @m.x99.m1[vth] @m.x99.m1[vgsteff] @m.x99.m1[vdsat] @m.x99.m1[vdseff] @m.x99.m1[isub] @m.x99.m1[id] @m.x99.m1[gm] @m.x99.m1[gds] @m.x99.m1[gmbs] @m.x100.m1[vth] @m.x100.m1[vgsteff] @m.x100.m1[vdsat] @m.x100.m1[vdseff] @m.x100.m1[isub] @m.x100.m1[id] @m.x100.m1[gm] @m.x100.m1[gds] @m.x100.m1[gmbs] @m.x101.m1[vth] @m.x101.m1[vgsteff] @m.x101.m1[vdsat] @m.x101.m1[vdseff] @m.x101.m1[isub] @m.x101.m1[id] @m.x101.m1[gm] @m.x101.m1[gds] @m.x101.m1[gmbs] @m.x102.m1[vth] @m.x102.m1[vgsteff] @m.x102.m1[vdsat] @m.x102.m1[vdseff] @m.x102.m1[isub] @m.x102.m1[id] @m.x102.m1[gm] @m.x102.m1[gds] @m.x102.m1[gmbs] @m.x103.m1[vth] @m.x103.m1[vgsteff] @m.x103.m1[vdsat] @m.x103.m1[vdseff] @m.x103.m1[isub] @m.x103.m1[id] @m.x103.m1[gm] @m.x103.m1[gds] @m.x103.m1[gmbs] @m.x104.m1[vth] @m.x104.m1[vgsteff] @m.x104.m1[vdsat] @m.x104.m1[vdseff] @m.x104.m1[isub] @m.x104.m1[id] @m.x104.m1[gm] @m.x104.m1[gds] @m.x104.m1[gmbs]
* reltol: 1e-3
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
