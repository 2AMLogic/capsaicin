* The pinned gf180mcu `pfet_05v0` device at the `typical` corner and 125 C: the
* default grid of docs/models.md at the default geometry of the `device-oracle` catalogue,
* 10 um by 0.5 um. The grid follows the nominal supply of the device, 5 V, and its
* polarity: the gate in 13 steps from 0 V to the supply, the drain in
* 5 steps from 0 V to the supply; the body takes
* 3 steps from 0 V to the reverse bias of the supply; the body outermost, then the drain, then the gate;
* 195 instances. The MOSFET inside the device is `m0`.
* The model-card reader (`capsaicin-modelcard`) selects the corner section and the bin
* and evaluates the bin's expressions and geometry terms.
* The nine quantities use the docs/models.md tolerance and floors. The deck needs
.include "$CAPSAICIN_PDK_GF180MCU/design.spice"
.lib "$CAPSAICIN_PDK_GF180MCU/sm141064.spice" typical
.temp 125
* observe: @m.x1.m0[vth] @m.x1.m0[vgsteff] @m.x1.m0[vdsat] @m.x1.m0[vdseff] @m.x1.m0[isub] @m.x1.m0[id] @m.x1.m0[gm] @m.x1.m0[gds] @m.x1.m0[gmbs] @m.x2.m0[vth] @m.x2.m0[vgsteff] @m.x2.m0[vdsat] @m.x2.m0[vdseff] @m.x2.m0[isub] @m.x2.m0[id] @m.x2.m0[gm] @m.x2.m0[gds] @m.x2.m0[gmbs] @m.x3.m0[vth] @m.x3.m0[vgsteff] @m.x3.m0[vdsat] @m.x3.m0[vdseff] @m.x3.m0[isub] @m.x3.m0[id] @m.x3.m0[gm] @m.x3.m0[gds] @m.x3.m0[gmbs] @m.x4.m0[vth] @m.x4.m0[vgsteff] @m.x4.m0[vdsat] @m.x4.m0[vdseff] @m.x4.m0[isub] @m.x4.m0[id] @m.x4.m0[gm] @m.x4.m0[gds] @m.x4.m0[gmbs] @m.x5.m0[vth] @m.x5.m0[vgsteff] @m.x5.m0[vdsat] @m.x5.m0[vdseff] @m.x5.m0[isub] @m.x5.m0[id] @m.x5.m0[gm] @m.x5.m0[gds] @m.x5.m0[gmbs] @m.x6.m0[vth] @m.x6.m0[vgsteff] @m.x6.m0[vdsat] @m.x6.m0[vdseff] @m.x6.m0[isub] @m.x6.m0[id] @m.x6.m0[gm] @m.x6.m0[gds] @m.x6.m0[gmbs] @m.x7.m0[vth] @m.x7.m0[vgsteff] @m.x7.m0[vdsat] @m.x7.m0[vdseff] @m.x7.m0[isub] @m.x7.m0[id] @m.x7.m0[gm] @m.x7.m0[gds] @m.x7.m0[gmbs] @m.x8.m0[vth] @m.x8.m0[vgsteff] @m.x8.m0[vdsat] @m.x8.m0[vdseff] @m.x8.m0[isub] @m.x8.m0[id] @m.x8.m0[gm] @m.x8.m0[gds] @m.x8.m0[gmbs] @m.x9.m0[vth] @m.x9.m0[vgsteff] @m.x9.m0[vdsat] @m.x9.m0[vdseff] @m.x9.m0[isub] @m.x9.m0[id] @m.x9.m0[gm] @m.x9.m0[gds] @m.x9.m0[gmbs] @m.x10.m0[vth] @m.x10.m0[vgsteff] @m.x10.m0[vdsat] @m.x10.m0[vdseff] @m.x10.m0[isub] @m.x10.m0[id] @m.x10.m0[gm] @m.x10.m0[gds] @m.x10.m0[gmbs] @m.x11.m0[vth] @m.x11.m0[vgsteff] @m.x11.m0[vdsat] @m.x11.m0[vdseff] @m.x11.m0[isub] @m.x11.m0[id] @m.x11.m0[gm] @m.x11.m0[gds] @m.x11.m0[gmbs] @m.x12.m0[vth] @m.x12.m0[vgsteff] @m.x12.m0[vdsat] @m.x12.m0[vdseff] @m.x12.m0[isub] @m.x12.m0[id] @m.x12.m0[gm] @m.x12.m0[gds] @m.x12.m0[gmbs] @m.x13.m0[vth] @m.x13.m0[vgsteff] @m.x13.m0[vdsat] @m.x13.m0[vdseff] @m.x13.m0[isub] @m.x13.m0[id] @m.x13.m0[gm] @m.x13.m0[gds] @m.x13.m0[gmbs] @m.x14.m0[vth] @m.x14.m0[vgsteff] @m.x14.m0[vdsat] @m.x14.m0[vdseff] @m.x14.m0[isub] @m.x14.m0[id] @m.x14.m0[gm] @m.x14.m0[gds] @m.x14.m0[gmbs] @m.x15.m0[vth] @m.x15.m0[vgsteff] @m.x15.m0[vdsat] @m.x15.m0[vdseff] @m.x15.m0[isub] @m.x15.m0[id] @m.x15.m0[gm] @m.x15.m0[gds] @m.x15.m0[gmbs] @m.x16.m0[vth] @m.x16.m0[vgsteff] @m.x16.m0[vdsat] @m.x16.m0[vdseff] @m.x16.m0[isub] @m.x16.m0[id] @m.x16.m0[gm] @m.x16.m0[gds] @m.x16.m0[gmbs] @m.x17.m0[vth] @m.x17.m0[vgsteff] @m.x17.m0[vdsat] @m.x17.m0[vdseff] @m.x17.m0[isub] @m.x17.m0[id] @m.x17.m0[gm] @m.x17.m0[gds] @m.x17.m0[gmbs] @m.x18.m0[vth] @m.x18.m0[vgsteff] @m.x18.m0[vdsat] @m.x18.m0[vdseff] @m.x18.m0[isub] @m.x18.m0[id] @m.x18.m0[gm] @m.x18.m0[gds] @m.x18.m0[gmbs] @m.x19.m0[vth] @m.x19.m0[vgsteff] @m.x19.m0[vdsat] @m.x19.m0[vdseff] @m.x19.m0[isub] @m.x19.m0[id] @m.x19.m0[gm] @m.x19.m0[gds] @m.x19.m0[gmbs] @m.x20.m0[vth] @m.x20.m0[vgsteff] @m.x20.m0[vdsat] @m.x20.m0[vdseff] @m.x20.m0[isub] @m.x20.m0[id] @m.x20.m0[gm] @m.x20.m0[gds] @m.x20.m0[gmbs] @m.x21.m0[vth] @m.x21.m0[vgsteff] @m.x21.m0[vdsat] @m.x21.m0[vdseff] @m.x21.m0[isub] @m.x21.m0[id] @m.x21.m0[gm] @m.x21.m0[gds] @m.x21.m0[gmbs] @m.x22.m0[vth] @m.x22.m0[vgsteff] @m.x22.m0[vdsat] @m.x22.m0[vdseff] @m.x22.m0[isub] @m.x22.m0[id] @m.x22.m0[gm] @m.x22.m0[gds] @m.x22.m0[gmbs] @m.x23.m0[vth] @m.x23.m0[vgsteff] @m.x23.m0[vdsat] @m.x23.m0[vdseff] @m.x23.m0[isub] @m.x23.m0[id] @m.x23.m0[gm] @m.x23.m0[gds] @m.x23.m0[gmbs] @m.x24.m0[vth] @m.x24.m0[vgsteff] @m.x24.m0[vdsat] @m.x24.m0[vdseff] @m.x24.m0[isub] @m.x24.m0[id] @m.x24.m0[gm] @m.x24.m0[gds] @m.x24.m0[gmbs] @m.x25.m0[vth] @m.x25.m0[vgsteff] @m.x25.m0[vdsat] @m.x25.m0[vdseff] @m.x25.m0[isub] @m.x25.m0[id] @m.x25.m0[gm] @m.x25.m0[gds] @m.x25.m0[gmbs] @m.x26.m0[vth] @m.x26.m0[vgsteff] @m.x26.m0[vdsat] @m.x26.m0[vdseff] @m.x26.m0[isub] @m.x26.m0[id] @m.x26.m0[gm] @m.x26.m0[gds] @m.x26.m0[gmbs] @m.x27.m0[vth] @m.x27.m0[vgsteff] @m.x27.m0[vdsat] @m.x27.m0[vdseff] @m.x27.m0[isub] @m.x27.m0[id] @m.x27.m0[gm] @m.x27.m0[gds] @m.x27.m0[gmbs] @m.x28.m0[vth] @m.x28.m0[vgsteff] @m.x28.m0[vdsat] @m.x28.m0[vdseff] @m.x28.m0[isub] @m.x28.m0[id] @m.x28.m0[gm] @m.x28.m0[gds] @m.x28.m0[gmbs] @m.x29.m0[vth] @m.x29.m0[vgsteff] @m.x29.m0[vdsat] @m.x29.m0[vdseff] @m.x29.m0[isub] @m.x29.m0[id] @m.x29.m0[gm] @m.x29.m0[gds] @m.x29.m0[gmbs] @m.x30.m0[vth] @m.x30.m0[vgsteff] @m.x30.m0[vdsat] @m.x30.m0[vdseff] @m.x30.m0[isub] @m.x30.m0[id] @m.x30.m0[gm] @m.x30.m0[gds] @m.x30.m0[gmbs] @m.x31.m0[vth] @m.x31.m0[vgsteff] @m.x31.m0[vdsat] @m.x31.m0[vdseff] @m.x31.m0[isub] @m.x31.m0[id] @m.x31.m0[gm] @m.x31.m0[gds] @m.x31.m0[gmbs] @m.x32.m0[vth] @m.x32.m0[vgsteff] @m.x32.m0[vdsat] @m.x32.m0[vdseff] @m.x32.m0[isub] @m.x32.m0[id] @m.x32.m0[gm] @m.x32.m0[gds] @m.x32.m0[gmbs] @m.x33.m0[vth] @m.x33.m0[vgsteff] @m.x33.m0[vdsat] @m.x33.m0[vdseff] @m.x33.m0[isub] @m.x33.m0[id] @m.x33.m0[gm] @m.x33.m0[gds] @m.x33.m0[gmbs] @m.x34.m0[vth] @m.x34.m0[vgsteff] @m.x34.m0[vdsat] @m.x34.m0[vdseff] @m.x34.m0[isub] @m.x34.m0[id] @m.x34.m0[gm] @m.x34.m0[gds] @m.x34.m0[gmbs] @m.x35.m0[vth] @m.x35.m0[vgsteff] @m.x35.m0[vdsat] @m.x35.m0[vdseff] @m.x35.m0[isub] @m.x35.m0[id] @m.x35.m0[gm] @m.x35.m0[gds] @m.x35.m0[gmbs] @m.x36.m0[vth] @m.x36.m0[vgsteff] @m.x36.m0[vdsat] @m.x36.m0[vdseff] @m.x36.m0[isub] @m.x36.m0[id] @m.x36.m0[gm] @m.x36.m0[gds] @m.x36.m0[gmbs] @m.x37.m0[vth] @m.x37.m0[vgsteff] @m.x37.m0[vdsat] @m.x37.m0[vdseff] @m.x37.m0[isub] @m.x37.m0[id] @m.x37.m0[gm] @m.x37.m0[gds] @m.x37.m0[gmbs] @m.x38.m0[vth] @m.x38.m0[vgsteff] @m.x38.m0[vdsat] @m.x38.m0[vdseff] @m.x38.m0[isub] @m.x38.m0[id] @m.x38.m0[gm] @m.x38.m0[gds] @m.x38.m0[gmbs] @m.x39.m0[vth] @m.x39.m0[vgsteff] @m.x39.m0[vdsat] @m.x39.m0[vdseff] @m.x39.m0[isub] @m.x39.m0[id] @m.x39.m0[gm] @m.x39.m0[gds] @m.x39.m0[gmbs] @m.x40.m0[vth] @m.x40.m0[vgsteff] @m.x40.m0[vdsat] @m.x40.m0[vdseff] @m.x40.m0[isub] @m.x40.m0[id] @m.x40.m0[gm] @m.x40.m0[gds] @m.x40.m0[gmbs] @m.x41.m0[vth] @m.x41.m0[vgsteff] @m.x41.m0[vdsat] @m.x41.m0[vdseff] @m.x41.m0[isub] @m.x41.m0[id] @m.x41.m0[gm] @m.x41.m0[gds] @m.x41.m0[gmbs] @m.x42.m0[vth] @m.x42.m0[vgsteff] @m.x42.m0[vdsat] @m.x42.m0[vdseff] @m.x42.m0[isub] @m.x42.m0[id] @m.x42.m0[gm] @m.x42.m0[gds] @m.x42.m0[gmbs] @m.x43.m0[vth] @m.x43.m0[vgsteff] @m.x43.m0[vdsat] @m.x43.m0[vdseff] @m.x43.m0[isub] @m.x43.m0[id] @m.x43.m0[gm] @m.x43.m0[gds] @m.x43.m0[gmbs] @m.x44.m0[vth] @m.x44.m0[vgsteff] @m.x44.m0[vdsat] @m.x44.m0[vdseff] @m.x44.m0[isub] @m.x44.m0[id] @m.x44.m0[gm] @m.x44.m0[gds] @m.x44.m0[gmbs] @m.x45.m0[vth] @m.x45.m0[vgsteff] @m.x45.m0[vdsat] @m.x45.m0[vdseff] @m.x45.m0[isub] @m.x45.m0[id] @m.x45.m0[gm] @m.x45.m0[gds] @m.x45.m0[gmbs] @m.x46.m0[vth] @m.x46.m0[vgsteff] @m.x46.m0[vdsat] @m.x46.m0[vdseff] @m.x46.m0[isub] @m.x46.m0[id] @m.x46.m0[gm] @m.x46.m0[gds] @m.x46.m0[gmbs] @m.x47.m0[vth] @m.x47.m0[vgsteff] @m.x47.m0[vdsat] @m.x47.m0[vdseff] @m.x47.m0[isub] @m.x47.m0[id] @m.x47.m0[gm] @m.x47.m0[gds] @m.x47.m0[gmbs] @m.x48.m0[vth] @m.x48.m0[vgsteff] @m.x48.m0[vdsat] @m.x48.m0[vdseff] @m.x48.m0[isub] @m.x48.m0[id] @m.x48.m0[gm] @m.x48.m0[gds] @m.x48.m0[gmbs] @m.x49.m0[vth] @m.x49.m0[vgsteff] @m.x49.m0[vdsat] @m.x49.m0[vdseff] @m.x49.m0[isub] @m.x49.m0[id] @m.x49.m0[gm] @m.x49.m0[gds] @m.x49.m0[gmbs] @m.x50.m0[vth] @m.x50.m0[vgsteff] @m.x50.m0[vdsat] @m.x50.m0[vdseff] @m.x50.m0[isub] @m.x50.m0[id] @m.x50.m0[gm] @m.x50.m0[gds] @m.x50.m0[gmbs] @m.x51.m0[vth] @m.x51.m0[vgsteff] @m.x51.m0[vdsat] @m.x51.m0[vdseff] @m.x51.m0[isub] @m.x51.m0[id] @m.x51.m0[gm] @m.x51.m0[gds] @m.x51.m0[gmbs] @m.x52.m0[vth] @m.x52.m0[vgsteff] @m.x52.m0[vdsat] @m.x52.m0[vdseff] @m.x52.m0[isub] @m.x52.m0[id] @m.x52.m0[gm] @m.x52.m0[gds] @m.x52.m0[gmbs] @m.x53.m0[vth] @m.x53.m0[vgsteff] @m.x53.m0[vdsat] @m.x53.m0[vdseff] @m.x53.m0[isub] @m.x53.m0[id] @m.x53.m0[gm] @m.x53.m0[gds] @m.x53.m0[gmbs] @m.x54.m0[vth] @m.x54.m0[vgsteff] @m.x54.m0[vdsat] @m.x54.m0[vdseff] @m.x54.m0[isub] @m.x54.m0[id] @m.x54.m0[gm] @m.x54.m0[gds] @m.x54.m0[gmbs] @m.x55.m0[vth] @m.x55.m0[vgsteff] @m.x55.m0[vdsat] @m.x55.m0[vdseff] @m.x55.m0[isub] @m.x55.m0[id] @m.x55.m0[gm] @m.x55.m0[gds] @m.x55.m0[gmbs] @m.x56.m0[vth] @m.x56.m0[vgsteff] @m.x56.m0[vdsat] @m.x56.m0[vdseff] @m.x56.m0[isub] @m.x56.m0[id] @m.x56.m0[gm] @m.x56.m0[gds] @m.x56.m0[gmbs] @m.x57.m0[vth] @m.x57.m0[vgsteff] @m.x57.m0[vdsat] @m.x57.m0[vdseff] @m.x57.m0[isub] @m.x57.m0[id] @m.x57.m0[gm] @m.x57.m0[gds] @m.x57.m0[gmbs] @m.x58.m0[vth] @m.x58.m0[vgsteff] @m.x58.m0[vdsat] @m.x58.m0[vdseff] @m.x58.m0[isub] @m.x58.m0[id] @m.x58.m0[gm] @m.x58.m0[gds] @m.x58.m0[gmbs] @m.x59.m0[vth] @m.x59.m0[vgsteff] @m.x59.m0[vdsat] @m.x59.m0[vdseff] @m.x59.m0[isub] @m.x59.m0[id] @m.x59.m0[gm] @m.x59.m0[gds] @m.x59.m0[gmbs] @m.x60.m0[vth] @m.x60.m0[vgsteff] @m.x60.m0[vdsat] @m.x60.m0[vdseff] @m.x60.m0[isub] @m.x60.m0[id] @m.x60.m0[gm] @m.x60.m0[gds] @m.x60.m0[gmbs] @m.x61.m0[vth] @m.x61.m0[vgsteff] @m.x61.m0[vdsat] @m.x61.m0[vdseff] @m.x61.m0[isub] @m.x61.m0[id] @m.x61.m0[gm] @m.x61.m0[gds] @m.x61.m0[gmbs] @m.x62.m0[vth] @m.x62.m0[vgsteff] @m.x62.m0[vdsat] @m.x62.m0[vdseff] @m.x62.m0[isub] @m.x62.m0[id] @m.x62.m0[gm] @m.x62.m0[gds] @m.x62.m0[gmbs] @m.x63.m0[vth] @m.x63.m0[vgsteff] @m.x63.m0[vdsat] @m.x63.m0[vdseff] @m.x63.m0[isub] @m.x63.m0[id] @m.x63.m0[gm] @m.x63.m0[gds] @m.x63.m0[gmbs] @m.x64.m0[vth] @m.x64.m0[vgsteff] @m.x64.m0[vdsat] @m.x64.m0[vdseff] @m.x64.m0[isub] @m.x64.m0[id] @m.x64.m0[gm] @m.x64.m0[gds] @m.x64.m0[gmbs] @m.x65.m0[vth] @m.x65.m0[vgsteff] @m.x65.m0[vdsat] @m.x65.m0[vdseff] @m.x65.m0[isub] @m.x65.m0[id] @m.x65.m0[gm] @m.x65.m0[gds] @m.x65.m0[gmbs] @m.x66.m0[vth] @m.x66.m0[vgsteff] @m.x66.m0[vdsat] @m.x66.m0[vdseff] @m.x66.m0[isub] @m.x66.m0[id] @m.x66.m0[gm] @m.x66.m0[gds] @m.x66.m0[gmbs] @m.x67.m0[vth] @m.x67.m0[vgsteff] @m.x67.m0[vdsat] @m.x67.m0[vdseff] @m.x67.m0[isub] @m.x67.m0[id] @m.x67.m0[gm] @m.x67.m0[gds] @m.x67.m0[gmbs] @m.x68.m0[vth] @m.x68.m0[vgsteff] @m.x68.m0[vdsat] @m.x68.m0[vdseff] @m.x68.m0[isub] @m.x68.m0[id] @m.x68.m0[gm] @m.x68.m0[gds] @m.x68.m0[gmbs] @m.x69.m0[vth] @m.x69.m0[vgsteff] @m.x69.m0[vdsat] @m.x69.m0[vdseff] @m.x69.m0[isub] @m.x69.m0[id] @m.x69.m0[gm] @m.x69.m0[gds] @m.x69.m0[gmbs] @m.x70.m0[vth] @m.x70.m0[vgsteff] @m.x70.m0[vdsat] @m.x70.m0[vdseff] @m.x70.m0[isub] @m.x70.m0[id] @m.x70.m0[gm] @m.x70.m0[gds] @m.x70.m0[gmbs] @m.x71.m0[vth] @m.x71.m0[vgsteff] @m.x71.m0[vdsat] @m.x71.m0[vdseff] @m.x71.m0[isub] @m.x71.m0[id] @m.x71.m0[gm] @m.x71.m0[gds] @m.x71.m0[gmbs] @m.x72.m0[vth] @m.x72.m0[vgsteff] @m.x72.m0[vdsat] @m.x72.m0[vdseff] @m.x72.m0[isub] @m.x72.m0[id] @m.x72.m0[gm] @m.x72.m0[gds] @m.x72.m0[gmbs] @m.x73.m0[vth] @m.x73.m0[vgsteff] @m.x73.m0[vdsat] @m.x73.m0[vdseff] @m.x73.m0[isub] @m.x73.m0[id] @m.x73.m0[gm] @m.x73.m0[gds] @m.x73.m0[gmbs] @m.x74.m0[vth] @m.x74.m0[vgsteff] @m.x74.m0[vdsat] @m.x74.m0[vdseff] @m.x74.m0[isub] @m.x74.m0[id] @m.x74.m0[gm] @m.x74.m0[gds] @m.x74.m0[gmbs] @m.x75.m0[vth] @m.x75.m0[vgsteff] @m.x75.m0[vdsat] @m.x75.m0[vdseff] @m.x75.m0[isub] @m.x75.m0[id] @m.x75.m0[gm] @m.x75.m0[gds] @m.x75.m0[gmbs] @m.x76.m0[vth] @m.x76.m0[vgsteff] @m.x76.m0[vdsat] @m.x76.m0[vdseff] @m.x76.m0[isub] @m.x76.m0[id] @m.x76.m0[gm] @m.x76.m0[gds] @m.x76.m0[gmbs] @m.x77.m0[vth] @m.x77.m0[vgsteff] @m.x77.m0[vdsat] @m.x77.m0[vdseff] @m.x77.m0[isub] @m.x77.m0[id] @m.x77.m0[gm] @m.x77.m0[gds] @m.x77.m0[gmbs] @m.x78.m0[vth] @m.x78.m0[vgsteff] @m.x78.m0[vdsat] @m.x78.m0[vdseff] @m.x78.m0[isub] @m.x78.m0[id] @m.x78.m0[gm] @m.x78.m0[gds] @m.x78.m0[gmbs] @m.x79.m0[vth] @m.x79.m0[vgsteff] @m.x79.m0[vdsat] @m.x79.m0[vdseff] @m.x79.m0[isub] @m.x79.m0[id] @m.x79.m0[gm] @m.x79.m0[gds] @m.x79.m0[gmbs] @m.x80.m0[vth] @m.x80.m0[vgsteff] @m.x80.m0[vdsat] @m.x80.m0[vdseff] @m.x80.m0[isub] @m.x80.m0[id] @m.x80.m0[gm] @m.x80.m0[gds] @m.x80.m0[gmbs] @m.x81.m0[vth] @m.x81.m0[vgsteff] @m.x81.m0[vdsat] @m.x81.m0[vdseff] @m.x81.m0[isub] @m.x81.m0[id] @m.x81.m0[gm] @m.x81.m0[gds] @m.x81.m0[gmbs] @m.x82.m0[vth] @m.x82.m0[vgsteff] @m.x82.m0[vdsat] @m.x82.m0[vdseff] @m.x82.m0[isub] @m.x82.m0[id] @m.x82.m0[gm] @m.x82.m0[gds] @m.x82.m0[gmbs] @m.x83.m0[vth] @m.x83.m0[vgsteff] @m.x83.m0[vdsat] @m.x83.m0[vdseff] @m.x83.m0[isub] @m.x83.m0[id] @m.x83.m0[gm] @m.x83.m0[gds] @m.x83.m0[gmbs] @m.x84.m0[vth] @m.x84.m0[vgsteff] @m.x84.m0[vdsat] @m.x84.m0[vdseff] @m.x84.m0[isub] @m.x84.m0[id] @m.x84.m0[gm] @m.x84.m0[gds] @m.x84.m0[gmbs] @m.x85.m0[vth] @m.x85.m0[vgsteff] @m.x85.m0[vdsat] @m.x85.m0[vdseff] @m.x85.m0[isub] @m.x85.m0[id] @m.x85.m0[gm] @m.x85.m0[gds] @m.x85.m0[gmbs] @m.x86.m0[vth] @m.x86.m0[vgsteff] @m.x86.m0[vdsat] @m.x86.m0[vdseff] @m.x86.m0[isub] @m.x86.m0[id] @m.x86.m0[gm] @m.x86.m0[gds] @m.x86.m0[gmbs] @m.x87.m0[vth] @m.x87.m0[vgsteff] @m.x87.m0[vdsat] @m.x87.m0[vdseff] @m.x87.m0[isub] @m.x87.m0[id] @m.x87.m0[gm] @m.x87.m0[gds] @m.x87.m0[gmbs] @m.x88.m0[vth] @m.x88.m0[vgsteff] @m.x88.m0[vdsat] @m.x88.m0[vdseff] @m.x88.m0[isub] @m.x88.m0[id] @m.x88.m0[gm] @m.x88.m0[gds] @m.x88.m0[gmbs] @m.x89.m0[vth] @m.x89.m0[vgsteff] @m.x89.m0[vdsat] @m.x89.m0[vdseff] @m.x89.m0[isub] @m.x89.m0[id] @m.x89.m0[gm] @m.x89.m0[gds] @m.x89.m0[gmbs] @m.x90.m0[vth] @m.x90.m0[vgsteff] @m.x90.m0[vdsat] @m.x90.m0[vdseff] @m.x90.m0[isub] @m.x90.m0[id] @m.x90.m0[gm] @m.x90.m0[gds] @m.x90.m0[gmbs] @m.x91.m0[vth] @m.x91.m0[vgsteff] @m.x91.m0[vdsat] @m.x91.m0[vdseff] @m.x91.m0[isub] @m.x91.m0[id] @m.x91.m0[gm] @m.x91.m0[gds] @m.x91.m0[gmbs] @m.x92.m0[vth] @m.x92.m0[vgsteff] @m.x92.m0[vdsat] @m.x92.m0[vdseff] @m.x92.m0[isub] @m.x92.m0[id] @m.x92.m0[gm] @m.x92.m0[gds] @m.x92.m0[gmbs] @m.x93.m0[vth] @m.x93.m0[vgsteff] @m.x93.m0[vdsat] @m.x93.m0[vdseff] @m.x93.m0[isub] @m.x93.m0[id] @m.x93.m0[gm] @m.x93.m0[gds] @m.x93.m0[gmbs] @m.x94.m0[vth] @m.x94.m0[vgsteff] @m.x94.m0[vdsat] @m.x94.m0[vdseff] @m.x94.m0[isub] @m.x94.m0[id] @m.x94.m0[gm] @m.x94.m0[gds] @m.x94.m0[gmbs] @m.x95.m0[vth] @m.x95.m0[vgsteff] @m.x95.m0[vdsat] @m.x95.m0[vdseff] @m.x95.m0[isub] @m.x95.m0[id] @m.x95.m0[gm] @m.x95.m0[gds] @m.x95.m0[gmbs] @m.x96.m0[vth] @m.x96.m0[vgsteff] @m.x96.m0[vdsat] @m.x96.m0[vdseff] @m.x96.m0[isub] @m.x96.m0[id] @m.x96.m0[gm] @m.x96.m0[gds] @m.x96.m0[gmbs] @m.x97.m0[vth] @m.x97.m0[vgsteff] @m.x97.m0[vdsat] @m.x97.m0[vdseff] @m.x97.m0[isub] @m.x97.m0[id] @m.x97.m0[gm] @m.x97.m0[gds] @m.x97.m0[gmbs] @m.x98.m0[vth] @m.x98.m0[vgsteff] @m.x98.m0[vdsat] @m.x98.m0[vdseff] @m.x98.m0[isub] @m.x98.m0[id] @m.x98.m0[gm] @m.x98.m0[gds] @m.x98.m0[gmbs] @m.x99.m0[vth] @m.x99.m0[vgsteff] @m.x99.m0[vdsat] @m.x99.m0[vdseff] @m.x99.m0[isub] @m.x99.m0[id] @m.x99.m0[gm] @m.x99.m0[gds] @m.x99.m0[gmbs] @m.x100.m0[vth] @m.x100.m0[vgsteff] @m.x100.m0[vdsat] @m.x100.m0[vdseff] @m.x100.m0[isub] @m.x100.m0[id] @m.x100.m0[gm] @m.x100.m0[gds] @m.x100.m0[gmbs] @m.x101.m0[vth] @m.x101.m0[vgsteff] @m.x101.m0[vdsat] @m.x101.m0[vdseff] @m.x101.m0[isub] @m.x101.m0[id] @m.x101.m0[gm] @m.x101.m0[gds] @m.x101.m0[gmbs] @m.x102.m0[vth] @m.x102.m0[vgsteff] @m.x102.m0[vdsat] @m.x102.m0[vdseff] @m.x102.m0[isub] @m.x102.m0[id] @m.x102.m0[gm] @m.x102.m0[gds] @m.x102.m0[gmbs] @m.x103.m0[vth] @m.x103.m0[vgsteff] @m.x103.m0[vdsat] @m.x103.m0[vdseff] @m.x103.m0[isub] @m.x103.m0[id] @m.x103.m0[gm] @m.x103.m0[gds] @m.x103.m0[gmbs] @m.x104.m0[vth] @m.x104.m0[vgsteff] @m.x104.m0[vdsat] @m.x104.m0[vdseff] @m.x104.m0[isub] @m.x104.m0[id] @m.x104.m0[gm] @m.x104.m0[gds] @m.x104.m0[gmbs] @m.x105.m0[vth] @m.x105.m0[vgsteff] @m.x105.m0[vdsat] @m.x105.m0[vdseff] @m.x105.m0[isub] @m.x105.m0[id] @m.x105.m0[gm] @m.x105.m0[gds] @m.x105.m0[gmbs] @m.x106.m0[vth] @m.x106.m0[vgsteff] @m.x106.m0[vdsat] @m.x106.m0[vdseff] @m.x106.m0[isub] @m.x106.m0[id] @m.x106.m0[gm] @m.x106.m0[gds] @m.x106.m0[gmbs] @m.x107.m0[vth] @m.x107.m0[vgsteff] @m.x107.m0[vdsat] @m.x107.m0[vdseff] @m.x107.m0[isub] @m.x107.m0[id] @m.x107.m0[gm] @m.x107.m0[gds] @m.x107.m0[gmbs] @m.x108.m0[vth] @m.x108.m0[vgsteff] @m.x108.m0[vdsat] @m.x108.m0[vdseff] @m.x108.m0[isub] @m.x108.m0[id] @m.x108.m0[gm] @m.x108.m0[gds] @m.x108.m0[gmbs] @m.x109.m0[vth] @m.x109.m0[vgsteff] @m.x109.m0[vdsat] @m.x109.m0[vdseff] @m.x109.m0[isub] @m.x109.m0[id] @m.x109.m0[gm] @m.x109.m0[gds] @m.x109.m0[gmbs] @m.x110.m0[vth] @m.x110.m0[vgsteff] @m.x110.m0[vdsat] @m.x110.m0[vdseff] @m.x110.m0[isub] @m.x110.m0[id] @m.x110.m0[gm] @m.x110.m0[gds] @m.x110.m0[gmbs] @m.x111.m0[vth] @m.x111.m0[vgsteff] @m.x111.m0[vdsat] @m.x111.m0[vdseff] @m.x111.m0[isub] @m.x111.m0[id] @m.x111.m0[gm] @m.x111.m0[gds] @m.x111.m0[gmbs] @m.x112.m0[vth] @m.x112.m0[vgsteff] @m.x112.m0[vdsat] @m.x112.m0[vdseff] @m.x112.m0[isub] @m.x112.m0[id] @m.x112.m0[gm] @m.x112.m0[gds] @m.x112.m0[gmbs] @m.x113.m0[vth] @m.x113.m0[vgsteff] @m.x113.m0[vdsat] @m.x113.m0[vdseff] @m.x113.m0[isub] @m.x113.m0[id] @m.x113.m0[gm] @m.x113.m0[gds] @m.x113.m0[gmbs] @m.x114.m0[vth] @m.x114.m0[vgsteff] @m.x114.m0[vdsat] @m.x114.m0[vdseff] @m.x114.m0[isub] @m.x114.m0[id] @m.x114.m0[gm] @m.x114.m0[gds] @m.x114.m0[gmbs] @m.x115.m0[vth] @m.x115.m0[vgsteff] @m.x115.m0[vdsat] @m.x115.m0[vdseff] @m.x115.m0[isub] @m.x115.m0[id] @m.x115.m0[gm] @m.x115.m0[gds] @m.x115.m0[gmbs] @m.x116.m0[vth] @m.x116.m0[vgsteff] @m.x116.m0[vdsat] @m.x116.m0[vdseff] @m.x116.m0[isub] @m.x116.m0[id] @m.x116.m0[gm] @m.x116.m0[gds] @m.x116.m0[gmbs] @m.x117.m0[vth] @m.x117.m0[vgsteff] @m.x117.m0[vdsat] @m.x117.m0[vdseff] @m.x117.m0[isub] @m.x117.m0[id] @m.x117.m0[gm] @m.x117.m0[gds] @m.x117.m0[gmbs] @m.x118.m0[vth] @m.x118.m0[vgsteff] @m.x118.m0[vdsat] @m.x118.m0[vdseff] @m.x118.m0[isub] @m.x118.m0[id] @m.x118.m0[gm] @m.x118.m0[gds] @m.x118.m0[gmbs] @m.x119.m0[vth] @m.x119.m0[vgsteff] @m.x119.m0[vdsat] @m.x119.m0[vdseff] @m.x119.m0[isub] @m.x119.m0[id] @m.x119.m0[gm] @m.x119.m0[gds] @m.x119.m0[gmbs] @m.x120.m0[vth] @m.x120.m0[vgsteff] @m.x120.m0[vdsat] @m.x120.m0[vdseff] @m.x120.m0[isub] @m.x120.m0[id] @m.x120.m0[gm] @m.x120.m0[gds] @m.x120.m0[gmbs] @m.x121.m0[vth] @m.x121.m0[vgsteff] @m.x121.m0[vdsat] @m.x121.m0[vdseff] @m.x121.m0[isub] @m.x121.m0[id] @m.x121.m0[gm] @m.x121.m0[gds] @m.x121.m0[gmbs] @m.x122.m0[vth] @m.x122.m0[vgsteff] @m.x122.m0[vdsat] @m.x122.m0[vdseff] @m.x122.m0[isub] @m.x122.m0[id] @m.x122.m0[gm] @m.x122.m0[gds] @m.x122.m0[gmbs] @m.x123.m0[vth] @m.x123.m0[vgsteff] @m.x123.m0[vdsat] @m.x123.m0[vdseff] @m.x123.m0[isub] @m.x123.m0[id] @m.x123.m0[gm] @m.x123.m0[gds] @m.x123.m0[gmbs] @m.x124.m0[vth] @m.x124.m0[vgsteff] @m.x124.m0[vdsat] @m.x124.m0[vdseff] @m.x124.m0[isub] @m.x124.m0[id] @m.x124.m0[gm] @m.x124.m0[gds] @m.x124.m0[gmbs] @m.x125.m0[vth] @m.x125.m0[vgsteff] @m.x125.m0[vdsat] @m.x125.m0[vdseff] @m.x125.m0[isub] @m.x125.m0[id] @m.x125.m0[gm] @m.x125.m0[gds] @m.x125.m0[gmbs] @m.x126.m0[vth] @m.x126.m0[vgsteff] @m.x126.m0[vdsat] @m.x126.m0[vdseff] @m.x126.m0[isub] @m.x126.m0[id] @m.x126.m0[gm] @m.x126.m0[gds] @m.x126.m0[gmbs] @m.x127.m0[vth] @m.x127.m0[vgsteff] @m.x127.m0[vdsat] @m.x127.m0[vdseff] @m.x127.m0[isub] @m.x127.m0[id] @m.x127.m0[gm] @m.x127.m0[gds] @m.x127.m0[gmbs] @m.x128.m0[vth] @m.x128.m0[vgsteff] @m.x128.m0[vdsat] @m.x128.m0[vdseff] @m.x128.m0[isub] @m.x128.m0[id] @m.x128.m0[gm] @m.x128.m0[gds] @m.x128.m0[gmbs] @m.x129.m0[vth] @m.x129.m0[vgsteff] @m.x129.m0[vdsat] @m.x129.m0[vdseff] @m.x129.m0[isub] @m.x129.m0[id] @m.x129.m0[gm] @m.x129.m0[gds] @m.x129.m0[gmbs] @m.x130.m0[vth] @m.x130.m0[vgsteff] @m.x130.m0[vdsat] @m.x130.m0[vdseff] @m.x130.m0[isub] @m.x130.m0[id] @m.x130.m0[gm] @m.x130.m0[gds] @m.x130.m0[gmbs] @m.x131.m0[vth] @m.x131.m0[vgsteff] @m.x131.m0[vdsat] @m.x131.m0[vdseff] @m.x131.m0[isub] @m.x131.m0[id] @m.x131.m0[gm] @m.x131.m0[gds] @m.x131.m0[gmbs] @m.x132.m0[vth] @m.x132.m0[vgsteff] @m.x132.m0[vdsat] @m.x132.m0[vdseff] @m.x132.m0[isub] @m.x132.m0[id] @m.x132.m0[gm] @m.x132.m0[gds] @m.x132.m0[gmbs] @m.x133.m0[vth] @m.x133.m0[vgsteff] @m.x133.m0[vdsat] @m.x133.m0[vdseff] @m.x133.m0[isub] @m.x133.m0[id] @m.x133.m0[gm] @m.x133.m0[gds] @m.x133.m0[gmbs] @m.x134.m0[vth] @m.x134.m0[vgsteff] @m.x134.m0[vdsat] @m.x134.m0[vdseff] @m.x134.m0[isub] @m.x134.m0[id] @m.x134.m0[gm] @m.x134.m0[gds] @m.x134.m0[gmbs] @m.x135.m0[vth] @m.x135.m0[vgsteff] @m.x135.m0[vdsat] @m.x135.m0[vdseff] @m.x135.m0[isub] @m.x135.m0[id] @m.x135.m0[gm] @m.x135.m0[gds] @m.x135.m0[gmbs] @m.x136.m0[vth] @m.x136.m0[vgsteff] @m.x136.m0[vdsat] @m.x136.m0[vdseff] @m.x136.m0[isub] @m.x136.m0[id] @m.x136.m0[gm] @m.x136.m0[gds] @m.x136.m0[gmbs] @m.x137.m0[vth] @m.x137.m0[vgsteff] @m.x137.m0[vdsat] @m.x137.m0[vdseff] @m.x137.m0[isub] @m.x137.m0[id] @m.x137.m0[gm] @m.x137.m0[gds] @m.x137.m0[gmbs] @m.x138.m0[vth] @m.x138.m0[vgsteff] @m.x138.m0[vdsat] @m.x138.m0[vdseff] @m.x138.m0[isub] @m.x138.m0[id] @m.x138.m0[gm] @m.x138.m0[gds] @m.x138.m0[gmbs] @m.x139.m0[vth] @m.x139.m0[vgsteff] @m.x139.m0[vdsat] @m.x139.m0[vdseff] @m.x139.m0[isub] @m.x139.m0[id] @m.x139.m0[gm] @m.x139.m0[gds] @m.x139.m0[gmbs] @m.x140.m0[vth] @m.x140.m0[vgsteff] @m.x140.m0[vdsat] @m.x140.m0[vdseff] @m.x140.m0[isub] @m.x140.m0[id] @m.x140.m0[gm] @m.x140.m0[gds] @m.x140.m0[gmbs] @m.x141.m0[vth] @m.x141.m0[vgsteff] @m.x141.m0[vdsat] @m.x141.m0[vdseff] @m.x141.m0[isub] @m.x141.m0[id] @m.x141.m0[gm] @m.x141.m0[gds] @m.x141.m0[gmbs] @m.x142.m0[vth] @m.x142.m0[vgsteff] @m.x142.m0[vdsat] @m.x142.m0[vdseff] @m.x142.m0[isub] @m.x142.m0[id] @m.x142.m0[gm] @m.x142.m0[gds] @m.x142.m0[gmbs] @m.x143.m0[vth] @m.x143.m0[vgsteff] @m.x143.m0[vdsat] @m.x143.m0[vdseff] @m.x143.m0[isub] @m.x143.m0[id] @m.x143.m0[gm] @m.x143.m0[gds] @m.x143.m0[gmbs] @m.x144.m0[vth] @m.x144.m0[vgsteff] @m.x144.m0[vdsat] @m.x144.m0[vdseff] @m.x144.m0[isub] @m.x144.m0[id] @m.x144.m0[gm] @m.x144.m0[gds] @m.x144.m0[gmbs] @m.x145.m0[vth] @m.x145.m0[vgsteff] @m.x145.m0[vdsat] @m.x145.m0[vdseff] @m.x145.m0[isub] @m.x145.m0[id] @m.x145.m0[gm] @m.x145.m0[gds] @m.x145.m0[gmbs] @m.x146.m0[vth] @m.x146.m0[vgsteff] @m.x146.m0[vdsat] @m.x146.m0[vdseff] @m.x146.m0[isub] @m.x146.m0[id] @m.x146.m0[gm] @m.x146.m0[gds] @m.x146.m0[gmbs] @m.x147.m0[vth] @m.x147.m0[vgsteff] @m.x147.m0[vdsat] @m.x147.m0[vdseff] @m.x147.m0[isub] @m.x147.m0[id] @m.x147.m0[gm] @m.x147.m0[gds] @m.x147.m0[gmbs] @m.x148.m0[vth] @m.x148.m0[vgsteff] @m.x148.m0[vdsat] @m.x148.m0[vdseff] @m.x148.m0[isub] @m.x148.m0[id] @m.x148.m0[gm] @m.x148.m0[gds] @m.x148.m0[gmbs] @m.x149.m0[vth] @m.x149.m0[vgsteff] @m.x149.m0[vdsat] @m.x149.m0[vdseff] @m.x149.m0[isub] @m.x149.m0[id] @m.x149.m0[gm] @m.x149.m0[gds] @m.x149.m0[gmbs] @m.x150.m0[vth] @m.x150.m0[vgsteff] @m.x150.m0[vdsat] @m.x150.m0[vdseff] @m.x150.m0[isub] @m.x150.m0[id] @m.x150.m0[gm] @m.x150.m0[gds] @m.x150.m0[gmbs] @m.x151.m0[vth] @m.x151.m0[vgsteff] @m.x151.m0[vdsat] @m.x151.m0[vdseff] @m.x151.m0[isub] @m.x151.m0[id] @m.x151.m0[gm] @m.x151.m0[gds] @m.x151.m0[gmbs] @m.x152.m0[vth] @m.x152.m0[vgsteff] @m.x152.m0[vdsat] @m.x152.m0[vdseff] @m.x152.m0[isub] @m.x152.m0[id] @m.x152.m0[gm] @m.x152.m0[gds] @m.x152.m0[gmbs] @m.x153.m0[vth] @m.x153.m0[vgsteff] @m.x153.m0[vdsat] @m.x153.m0[vdseff] @m.x153.m0[isub] @m.x153.m0[id] @m.x153.m0[gm] @m.x153.m0[gds] @m.x153.m0[gmbs] @m.x154.m0[vth] @m.x154.m0[vgsteff] @m.x154.m0[vdsat] @m.x154.m0[vdseff] @m.x154.m0[isub] @m.x154.m0[id] @m.x154.m0[gm] @m.x154.m0[gds] @m.x154.m0[gmbs] @m.x155.m0[vth] @m.x155.m0[vgsteff] @m.x155.m0[vdsat] @m.x155.m0[vdseff] @m.x155.m0[isub] @m.x155.m0[id] @m.x155.m0[gm] @m.x155.m0[gds] @m.x155.m0[gmbs] @m.x156.m0[vth] @m.x156.m0[vgsteff] @m.x156.m0[vdsat] @m.x156.m0[vdseff] @m.x156.m0[isub] @m.x156.m0[id] @m.x156.m0[gm] @m.x156.m0[gds] @m.x156.m0[gmbs] @m.x157.m0[vth] @m.x157.m0[vgsteff] @m.x157.m0[vdsat] @m.x157.m0[vdseff] @m.x157.m0[isub] @m.x157.m0[id] @m.x157.m0[gm] @m.x157.m0[gds] @m.x157.m0[gmbs] @m.x158.m0[vth] @m.x158.m0[vgsteff] @m.x158.m0[vdsat] @m.x158.m0[vdseff] @m.x158.m0[isub] @m.x158.m0[id] @m.x158.m0[gm] @m.x158.m0[gds] @m.x158.m0[gmbs] @m.x159.m0[vth] @m.x159.m0[vgsteff] @m.x159.m0[vdsat] @m.x159.m0[vdseff] @m.x159.m0[isub] @m.x159.m0[id] @m.x159.m0[gm] @m.x159.m0[gds] @m.x159.m0[gmbs] @m.x160.m0[vth] @m.x160.m0[vgsteff] @m.x160.m0[vdsat] @m.x160.m0[vdseff] @m.x160.m0[isub] @m.x160.m0[id] @m.x160.m0[gm] @m.x160.m0[gds] @m.x160.m0[gmbs] @m.x161.m0[vth] @m.x161.m0[vgsteff] @m.x161.m0[vdsat] @m.x161.m0[vdseff] @m.x161.m0[isub] @m.x161.m0[id] @m.x161.m0[gm] @m.x161.m0[gds] @m.x161.m0[gmbs] @m.x162.m0[vth] @m.x162.m0[vgsteff] @m.x162.m0[vdsat] @m.x162.m0[vdseff] @m.x162.m0[isub] @m.x162.m0[id] @m.x162.m0[gm] @m.x162.m0[gds] @m.x162.m0[gmbs] @m.x163.m0[vth] @m.x163.m0[vgsteff] @m.x163.m0[vdsat] @m.x163.m0[vdseff] @m.x163.m0[isub] @m.x163.m0[id] @m.x163.m0[gm] @m.x163.m0[gds] @m.x163.m0[gmbs] @m.x164.m0[vth] @m.x164.m0[vgsteff] @m.x164.m0[vdsat] @m.x164.m0[vdseff] @m.x164.m0[isub] @m.x164.m0[id] @m.x164.m0[gm] @m.x164.m0[gds] @m.x164.m0[gmbs] @m.x165.m0[vth] @m.x165.m0[vgsteff] @m.x165.m0[vdsat] @m.x165.m0[vdseff] @m.x165.m0[isub] @m.x165.m0[id] @m.x165.m0[gm] @m.x165.m0[gds] @m.x165.m0[gmbs] @m.x166.m0[vth] @m.x166.m0[vgsteff] @m.x166.m0[vdsat] @m.x166.m0[vdseff] @m.x166.m0[isub] @m.x166.m0[id] @m.x166.m0[gm] @m.x166.m0[gds] @m.x166.m0[gmbs] @m.x167.m0[vth] @m.x167.m0[vgsteff] @m.x167.m0[vdsat] @m.x167.m0[vdseff] @m.x167.m0[isub] @m.x167.m0[id] @m.x167.m0[gm] @m.x167.m0[gds] @m.x167.m0[gmbs] @m.x168.m0[vth] @m.x168.m0[vgsteff] @m.x168.m0[vdsat] @m.x168.m0[vdseff] @m.x168.m0[isub] @m.x168.m0[id] @m.x168.m0[gm] @m.x168.m0[gds] @m.x168.m0[gmbs] @m.x169.m0[vth] @m.x169.m0[vgsteff] @m.x169.m0[vdsat] @m.x169.m0[vdseff] @m.x169.m0[isub] @m.x169.m0[id] @m.x169.m0[gm] @m.x169.m0[gds] @m.x169.m0[gmbs] @m.x170.m0[vth] @m.x170.m0[vgsteff] @m.x170.m0[vdsat] @m.x170.m0[vdseff] @m.x170.m0[isub] @m.x170.m0[id] @m.x170.m0[gm] @m.x170.m0[gds] @m.x170.m0[gmbs] @m.x171.m0[vth] @m.x171.m0[vgsteff] @m.x171.m0[vdsat] @m.x171.m0[vdseff] @m.x171.m0[isub] @m.x171.m0[id] @m.x171.m0[gm] @m.x171.m0[gds] @m.x171.m0[gmbs] @m.x172.m0[vth] @m.x172.m0[vgsteff] @m.x172.m0[vdsat] @m.x172.m0[vdseff] @m.x172.m0[isub] @m.x172.m0[id] @m.x172.m0[gm] @m.x172.m0[gds] @m.x172.m0[gmbs] @m.x173.m0[vth] @m.x173.m0[vgsteff] @m.x173.m0[vdsat] @m.x173.m0[vdseff] @m.x173.m0[isub] @m.x173.m0[id] @m.x173.m0[gm] @m.x173.m0[gds] @m.x173.m0[gmbs] @m.x174.m0[vth] @m.x174.m0[vgsteff] @m.x174.m0[vdsat] @m.x174.m0[vdseff] @m.x174.m0[isub] @m.x174.m0[id] @m.x174.m0[gm] @m.x174.m0[gds] @m.x174.m0[gmbs] @m.x175.m0[vth] @m.x175.m0[vgsteff] @m.x175.m0[vdsat] @m.x175.m0[vdseff] @m.x175.m0[isub] @m.x175.m0[id] @m.x175.m0[gm] @m.x175.m0[gds] @m.x175.m0[gmbs] @m.x176.m0[vth] @m.x176.m0[vgsteff] @m.x176.m0[vdsat] @m.x176.m0[vdseff] @m.x176.m0[isub] @m.x176.m0[id] @m.x176.m0[gm] @m.x176.m0[gds] @m.x176.m0[gmbs] @m.x177.m0[vth] @m.x177.m0[vgsteff] @m.x177.m0[vdsat] @m.x177.m0[vdseff] @m.x177.m0[isub] @m.x177.m0[id] @m.x177.m0[gm] @m.x177.m0[gds] @m.x177.m0[gmbs] @m.x178.m0[vth] @m.x178.m0[vgsteff] @m.x178.m0[vdsat] @m.x178.m0[vdseff] @m.x178.m0[isub] @m.x178.m0[id] @m.x178.m0[gm] @m.x178.m0[gds] @m.x178.m0[gmbs] @m.x179.m0[vth] @m.x179.m0[vgsteff] @m.x179.m0[vdsat] @m.x179.m0[vdseff] @m.x179.m0[isub] @m.x179.m0[id] @m.x179.m0[gm] @m.x179.m0[gds] @m.x179.m0[gmbs] @m.x180.m0[vth] @m.x180.m0[vgsteff] @m.x180.m0[vdsat] @m.x180.m0[vdseff] @m.x180.m0[isub] @m.x180.m0[id] @m.x180.m0[gm] @m.x180.m0[gds] @m.x180.m0[gmbs] @m.x181.m0[vth] @m.x181.m0[vgsteff] @m.x181.m0[vdsat] @m.x181.m0[vdseff] @m.x181.m0[isub] @m.x181.m0[id] @m.x181.m0[gm] @m.x181.m0[gds] @m.x181.m0[gmbs] @m.x182.m0[vth] @m.x182.m0[vgsteff] @m.x182.m0[vdsat] @m.x182.m0[vdseff] @m.x182.m0[isub] @m.x182.m0[id] @m.x182.m0[gm] @m.x182.m0[gds] @m.x182.m0[gmbs] @m.x183.m0[vth] @m.x183.m0[vgsteff] @m.x183.m0[vdsat] @m.x183.m0[vdseff] @m.x183.m0[isub] @m.x183.m0[id] @m.x183.m0[gm] @m.x183.m0[gds] @m.x183.m0[gmbs] @m.x184.m0[vth] @m.x184.m0[vgsteff] @m.x184.m0[vdsat] @m.x184.m0[vdseff] @m.x184.m0[isub] @m.x184.m0[id] @m.x184.m0[gm] @m.x184.m0[gds] @m.x184.m0[gmbs] @m.x185.m0[vth] @m.x185.m0[vgsteff] @m.x185.m0[vdsat] @m.x185.m0[vdseff] @m.x185.m0[isub] @m.x185.m0[id] @m.x185.m0[gm] @m.x185.m0[gds] @m.x185.m0[gmbs] @m.x186.m0[vth] @m.x186.m0[vgsteff] @m.x186.m0[vdsat] @m.x186.m0[vdseff] @m.x186.m0[isub] @m.x186.m0[id] @m.x186.m0[gm] @m.x186.m0[gds] @m.x186.m0[gmbs] @m.x187.m0[vth] @m.x187.m0[vgsteff] @m.x187.m0[vdsat] @m.x187.m0[vdseff] @m.x187.m0[isub] @m.x187.m0[id] @m.x187.m0[gm] @m.x187.m0[gds] @m.x187.m0[gmbs] @m.x188.m0[vth] @m.x188.m0[vgsteff] @m.x188.m0[vdsat] @m.x188.m0[vdseff] @m.x188.m0[isub] @m.x188.m0[id] @m.x188.m0[gm] @m.x188.m0[gds] @m.x188.m0[gmbs] @m.x189.m0[vth] @m.x189.m0[vgsteff] @m.x189.m0[vdsat] @m.x189.m0[vdseff] @m.x189.m0[isub] @m.x189.m0[id] @m.x189.m0[gm] @m.x189.m0[gds] @m.x189.m0[gmbs] @m.x190.m0[vth] @m.x190.m0[vgsteff] @m.x190.m0[vdsat] @m.x190.m0[vdseff] @m.x190.m0[isub] @m.x190.m0[id] @m.x190.m0[gm] @m.x190.m0[gds] @m.x190.m0[gmbs] @m.x191.m0[vth] @m.x191.m0[vgsteff] @m.x191.m0[vdsat] @m.x191.m0[vdseff] @m.x191.m0[isub] @m.x191.m0[id] @m.x191.m0[gm] @m.x191.m0[gds] @m.x191.m0[gmbs] @m.x192.m0[vth] @m.x192.m0[vgsteff] @m.x192.m0[vdsat] @m.x192.m0[vdseff] @m.x192.m0[isub] @m.x192.m0[id] @m.x192.m0[gm] @m.x192.m0[gds] @m.x192.m0[gmbs] @m.x193.m0[vth] @m.x193.m0[vgsteff] @m.x193.m0[vdsat] @m.x193.m0[vdseff] @m.x193.m0[isub] @m.x193.m0[id] @m.x193.m0[gm] @m.x193.m0[gds] @m.x193.m0[gmbs] @m.x194.m0[vth] @m.x194.m0[vgsteff] @m.x194.m0[vdsat] @m.x194.m0[vdseff] @m.x194.m0[isub] @m.x194.m0[id] @m.x194.m0[gm] @m.x194.m0[gds] @m.x194.m0[gmbs] @m.x195.m0[vth] @m.x195.m0[vgsteff] @m.x195.m0[vdsat] @m.x195.m0[vdseff] @m.x195.m0[isub] @m.x195.m0[id] @m.x195.m0[gm] @m.x195.m0[gds] @m.x195.m0[gmbs]
* reltol: 1e-3
x1 d1 g1 0 b1 pfet_05v0 w=10u l=0.5u
vd1 d1 0 0
vg1 g1 0 0
vb1 b1 0 0
x2 d2 g2 0 b2 pfet_05v0 w=10u l=0.5u
vd2 d2 0 0
vg2 g2 0 -0.416666667
vb2 b2 0 0
x3 d3 g3 0 b3 pfet_05v0 w=10u l=0.5u
vd3 d3 0 0
vg3 g3 0 -0.833333333
vb3 b3 0 0
x4 d4 g4 0 b4 pfet_05v0 w=10u l=0.5u
vd4 d4 0 0
vg4 g4 0 -1.25
vb4 b4 0 0
x5 d5 g5 0 b5 pfet_05v0 w=10u l=0.5u
vd5 d5 0 0
vg5 g5 0 -1.666666667
vb5 b5 0 0
x6 d6 g6 0 b6 pfet_05v0 w=10u l=0.5u
vd6 d6 0 0
vg6 g6 0 -2.083333333
vb6 b6 0 0
x7 d7 g7 0 b7 pfet_05v0 w=10u l=0.5u
vd7 d7 0 0
vg7 g7 0 -2.5
vb7 b7 0 0
x8 d8 g8 0 b8 pfet_05v0 w=10u l=0.5u
vd8 d8 0 0
vg8 g8 0 -2.916666667
vb8 b8 0 0
x9 d9 g9 0 b9 pfet_05v0 w=10u l=0.5u
vd9 d9 0 0
vg9 g9 0 -3.333333333
vb9 b9 0 0
x10 d10 g10 0 b10 pfet_05v0 w=10u l=0.5u
vd10 d10 0 0
vg10 g10 0 -3.75
vb10 b10 0 0
x11 d11 g11 0 b11 pfet_05v0 w=10u l=0.5u
vd11 d11 0 0
vg11 g11 0 -4.166666667
vb11 b11 0 0
x12 d12 g12 0 b12 pfet_05v0 w=10u l=0.5u
vd12 d12 0 0
vg12 g12 0 -4.583333333
vb12 b12 0 0
x13 d13 g13 0 b13 pfet_05v0 w=10u l=0.5u
vd13 d13 0 0
vg13 g13 0 -5
vb13 b13 0 0
x14 d14 g14 0 b14 pfet_05v0 w=10u l=0.5u
vd14 d14 0 -1.25
vg14 g14 0 0
vb14 b14 0 0
x15 d15 g15 0 b15 pfet_05v0 w=10u l=0.5u
vd15 d15 0 -1.25
vg15 g15 0 -0.416666667
vb15 b15 0 0
x16 d16 g16 0 b16 pfet_05v0 w=10u l=0.5u
vd16 d16 0 -1.25
vg16 g16 0 -0.833333333
vb16 b16 0 0
x17 d17 g17 0 b17 pfet_05v0 w=10u l=0.5u
vd17 d17 0 -1.25
vg17 g17 0 -1.25
vb17 b17 0 0
x18 d18 g18 0 b18 pfet_05v0 w=10u l=0.5u
vd18 d18 0 -1.25
vg18 g18 0 -1.666666667
vb18 b18 0 0
x19 d19 g19 0 b19 pfet_05v0 w=10u l=0.5u
vd19 d19 0 -1.25
vg19 g19 0 -2.083333333
vb19 b19 0 0
x20 d20 g20 0 b20 pfet_05v0 w=10u l=0.5u
vd20 d20 0 -1.25
vg20 g20 0 -2.5
vb20 b20 0 0
x21 d21 g21 0 b21 pfet_05v0 w=10u l=0.5u
vd21 d21 0 -1.25
vg21 g21 0 -2.916666667
vb21 b21 0 0
x22 d22 g22 0 b22 pfet_05v0 w=10u l=0.5u
vd22 d22 0 -1.25
vg22 g22 0 -3.333333333
vb22 b22 0 0
x23 d23 g23 0 b23 pfet_05v0 w=10u l=0.5u
vd23 d23 0 -1.25
vg23 g23 0 -3.75
vb23 b23 0 0
x24 d24 g24 0 b24 pfet_05v0 w=10u l=0.5u
vd24 d24 0 -1.25
vg24 g24 0 -4.166666667
vb24 b24 0 0
x25 d25 g25 0 b25 pfet_05v0 w=10u l=0.5u
vd25 d25 0 -1.25
vg25 g25 0 -4.583333333
vb25 b25 0 0
x26 d26 g26 0 b26 pfet_05v0 w=10u l=0.5u
vd26 d26 0 -1.25
vg26 g26 0 -5
vb26 b26 0 0
x27 d27 g27 0 b27 pfet_05v0 w=10u l=0.5u
vd27 d27 0 -2.5
vg27 g27 0 0
vb27 b27 0 0
x28 d28 g28 0 b28 pfet_05v0 w=10u l=0.5u
vd28 d28 0 -2.5
vg28 g28 0 -0.416666667
vb28 b28 0 0
x29 d29 g29 0 b29 pfet_05v0 w=10u l=0.5u
vd29 d29 0 -2.5
vg29 g29 0 -0.833333333
vb29 b29 0 0
x30 d30 g30 0 b30 pfet_05v0 w=10u l=0.5u
vd30 d30 0 -2.5
vg30 g30 0 -1.25
vb30 b30 0 0
x31 d31 g31 0 b31 pfet_05v0 w=10u l=0.5u
vd31 d31 0 -2.5
vg31 g31 0 -1.666666667
vb31 b31 0 0
x32 d32 g32 0 b32 pfet_05v0 w=10u l=0.5u
vd32 d32 0 -2.5
vg32 g32 0 -2.083333333
vb32 b32 0 0
x33 d33 g33 0 b33 pfet_05v0 w=10u l=0.5u
vd33 d33 0 -2.5
vg33 g33 0 -2.5
vb33 b33 0 0
x34 d34 g34 0 b34 pfet_05v0 w=10u l=0.5u
vd34 d34 0 -2.5
vg34 g34 0 -2.916666667
vb34 b34 0 0
x35 d35 g35 0 b35 pfet_05v0 w=10u l=0.5u
vd35 d35 0 -2.5
vg35 g35 0 -3.333333333
vb35 b35 0 0
x36 d36 g36 0 b36 pfet_05v0 w=10u l=0.5u
vd36 d36 0 -2.5
vg36 g36 0 -3.75
vb36 b36 0 0
x37 d37 g37 0 b37 pfet_05v0 w=10u l=0.5u
vd37 d37 0 -2.5
vg37 g37 0 -4.166666667
vb37 b37 0 0
x38 d38 g38 0 b38 pfet_05v0 w=10u l=0.5u
vd38 d38 0 -2.5
vg38 g38 0 -4.583333333
vb38 b38 0 0
x39 d39 g39 0 b39 pfet_05v0 w=10u l=0.5u
vd39 d39 0 -2.5
vg39 g39 0 -5
vb39 b39 0 0
x40 d40 g40 0 b40 pfet_05v0 w=10u l=0.5u
vd40 d40 0 -3.75
vg40 g40 0 0
vb40 b40 0 0
x41 d41 g41 0 b41 pfet_05v0 w=10u l=0.5u
vd41 d41 0 -3.75
vg41 g41 0 -0.416666667
vb41 b41 0 0
x42 d42 g42 0 b42 pfet_05v0 w=10u l=0.5u
vd42 d42 0 -3.75
vg42 g42 0 -0.833333333
vb42 b42 0 0
x43 d43 g43 0 b43 pfet_05v0 w=10u l=0.5u
vd43 d43 0 -3.75
vg43 g43 0 -1.25
vb43 b43 0 0
x44 d44 g44 0 b44 pfet_05v0 w=10u l=0.5u
vd44 d44 0 -3.75
vg44 g44 0 -1.666666667
vb44 b44 0 0
x45 d45 g45 0 b45 pfet_05v0 w=10u l=0.5u
vd45 d45 0 -3.75
vg45 g45 0 -2.083333333
vb45 b45 0 0
x46 d46 g46 0 b46 pfet_05v0 w=10u l=0.5u
vd46 d46 0 -3.75
vg46 g46 0 -2.5
vb46 b46 0 0
x47 d47 g47 0 b47 pfet_05v0 w=10u l=0.5u
vd47 d47 0 -3.75
vg47 g47 0 -2.916666667
vb47 b47 0 0
x48 d48 g48 0 b48 pfet_05v0 w=10u l=0.5u
vd48 d48 0 -3.75
vg48 g48 0 -3.333333333
vb48 b48 0 0
x49 d49 g49 0 b49 pfet_05v0 w=10u l=0.5u
vd49 d49 0 -3.75
vg49 g49 0 -3.75
vb49 b49 0 0
x50 d50 g50 0 b50 pfet_05v0 w=10u l=0.5u
vd50 d50 0 -3.75
vg50 g50 0 -4.166666667
vb50 b50 0 0
x51 d51 g51 0 b51 pfet_05v0 w=10u l=0.5u
vd51 d51 0 -3.75
vg51 g51 0 -4.583333333
vb51 b51 0 0
x52 d52 g52 0 b52 pfet_05v0 w=10u l=0.5u
vd52 d52 0 -3.75
vg52 g52 0 -5
vb52 b52 0 0
x53 d53 g53 0 b53 pfet_05v0 w=10u l=0.5u
vd53 d53 0 -5
vg53 g53 0 0
vb53 b53 0 0
x54 d54 g54 0 b54 pfet_05v0 w=10u l=0.5u
vd54 d54 0 -5
vg54 g54 0 -0.416666667
vb54 b54 0 0
x55 d55 g55 0 b55 pfet_05v0 w=10u l=0.5u
vd55 d55 0 -5
vg55 g55 0 -0.833333333
vb55 b55 0 0
x56 d56 g56 0 b56 pfet_05v0 w=10u l=0.5u
vd56 d56 0 -5
vg56 g56 0 -1.25
vb56 b56 0 0
x57 d57 g57 0 b57 pfet_05v0 w=10u l=0.5u
vd57 d57 0 -5
vg57 g57 0 -1.666666667
vb57 b57 0 0
x58 d58 g58 0 b58 pfet_05v0 w=10u l=0.5u
vd58 d58 0 -5
vg58 g58 0 -2.083333333
vb58 b58 0 0
x59 d59 g59 0 b59 pfet_05v0 w=10u l=0.5u
vd59 d59 0 -5
vg59 g59 0 -2.5
vb59 b59 0 0
x60 d60 g60 0 b60 pfet_05v0 w=10u l=0.5u
vd60 d60 0 -5
vg60 g60 0 -2.916666667
vb60 b60 0 0
x61 d61 g61 0 b61 pfet_05v0 w=10u l=0.5u
vd61 d61 0 -5
vg61 g61 0 -3.333333333
vb61 b61 0 0
x62 d62 g62 0 b62 pfet_05v0 w=10u l=0.5u
vd62 d62 0 -5
vg62 g62 0 -3.75
vb62 b62 0 0
x63 d63 g63 0 b63 pfet_05v0 w=10u l=0.5u
vd63 d63 0 -5
vg63 g63 0 -4.166666667
vb63 b63 0 0
x64 d64 g64 0 b64 pfet_05v0 w=10u l=0.5u
vd64 d64 0 -5
vg64 g64 0 -4.583333333
vb64 b64 0 0
x65 d65 g65 0 b65 pfet_05v0 w=10u l=0.5u
vd65 d65 0 -5
vg65 g65 0 -5
vb65 b65 0 0
x66 d66 g66 0 b66 pfet_05v0 w=10u l=0.5u
vd66 d66 0 0
vg66 g66 0 0
vb66 b66 0 2.5
x67 d67 g67 0 b67 pfet_05v0 w=10u l=0.5u
vd67 d67 0 0
vg67 g67 0 -0.416666667
vb67 b67 0 2.5
x68 d68 g68 0 b68 pfet_05v0 w=10u l=0.5u
vd68 d68 0 0
vg68 g68 0 -0.833333333
vb68 b68 0 2.5
x69 d69 g69 0 b69 pfet_05v0 w=10u l=0.5u
vd69 d69 0 0
vg69 g69 0 -1.25
vb69 b69 0 2.5
x70 d70 g70 0 b70 pfet_05v0 w=10u l=0.5u
vd70 d70 0 0
vg70 g70 0 -1.666666667
vb70 b70 0 2.5
x71 d71 g71 0 b71 pfet_05v0 w=10u l=0.5u
vd71 d71 0 0
vg71 g71 0 -2.083333333
vb71 b71 0 2.5
x72 d72 g72 0 b72 pfet_05v0 w=10u l=0.5u
vd72 d72 0 0
vg72 g72 0 -2.5
vb72 b72 0 2.5
x73 d73 g73 0 b73 pfet_05v0 w=10u l=0.5u
vd73 d73 0 0
vg73 g73 0 -2.916666667
vb73 b73 0 2.5
x74 d74 g74 0 b74 pfet_05v0 w=10u l=0.5u
vd74 d74 0 0
vg74 g74 0 -3.333333333
vb74 b74 0 2.5
x75 d75 g75 0 b75 pfet_05v0 w=10u l=0.5u
vd75 d75 0 0
vg75 g75 0 -3.75
vb75 b75 0 2.5
x76 d76 g76 0 b76 pfet_05v0 w=10u l=0.5u
vd76 d76 0 0
vg76 g76 0 -4.166666667
vb76 b76 0 2.5
x77 d77 g77 0 b77 pfet_05v0 w=10u l=0.5u
vd77 d77 0 0
vg77 g77 0 -4.583333333
vb77 b77 0 2.5
x78 d78 g78 0 b78 pfet_05v0 w=10u l=0.5u
vd78 d78 0 0
vg78 g78 0 -5
vb78 b78 0 2.5
x79 d79 g79 0 b79 pfet_05v0 w=10u l=0.5u
vd79 d79 0 -1.25
vg79 g79 0 0
vb79 b79 0 2.5
x80 d80 g80 0 b80 pfet_05v0 w=10u l=0.5u
vd80 d80 0 -1.25
vg80 g80 0 -0.416666667
vb80 b80 0 2.5
x81 d81 g81 0 b81 pfet_05v0 w=10u l=0.5u
vd81 d81 0 -1.25
vg81 g81 0 -0.833333333
vb81 b81 0 2.5
x82 d82 g82 0 b82 pfet_05v0 w=10u l=0.5u
vd82 d82 0 -1.25
vg82 g82 0 -1.25
vb82 b82 0 2.5
x83 d83 g83 0 b83 pfet_05v0 w=10u l=0.5u
vd83 d83 0 -1.25
vg83 g83 0 -1.666666667
vb83 b83 0 2.5
x84 d84 g84 0 b84 pfet_05v0 w=10u l=0.5u
vd84 d84 0 -1.25
vg84 g84 0 -2.083333333
vb84 b84 0 2.5
x85 d85 g85 0 b85 pfet_05v0 w=10u l=0.5u
vd85 d85 0 -1.25
vg85 g85 0 -2.5
vb85 b85 0 2.5
x86 d86 g86 0 b86 pfet_05v0 w=10u l=0.5u
vd86 d86 0 -1.25
vg86 g86 0 -2.916666667
vb86 b86 0 2.5
x87 d87 g87 0 b87 pfet_05v0 w=10u l=0.5u
vd87 d87 0 -1.25
vg87 g87 0 -3.333333333
vb87 b87 0 2.5
x88 d88 g88 0 b88 pfet_05v0 w=10u l=0.5u
vd88 d88 0 -1.25
vg88 g88 0 -3.75
vb88 b88 0 2.5
x89 d89 g89 0 b89 pfet_05v0 w=10u l=0.5u
vd89 d89 0 -1.25
vg89 g89 0 -4.166666667
vb89 b89 0 2.5
x90 d90 g90 0 b90 pfet_05v0 w=10u l=0.5u
vd90 d90 0 -1.25
vg90 g90 0 -4.583333333
vb90 b90 0 2.5
x91 d91 g91 0 b91 pfet_05v0 w=10u l=0.5u
vd91 d91 0 -1.25
vg91 g91 0 -5
vb91 b91 0 2.5
x92 d92 g92 0 b92 pfet_05v0 w=10u l=0.5u
vd92 d92 0 -2.5
vg92 g92 0 0
vb92 b92 0 2.5
x93 d93 g93 0 b93 pfet_05v0 w=10u l=0.5u
vd93 d93 0 -2.5
vg93 g93 0 -0.416666667
vb93 b93 0 2.5
x94 d94 g94 0 b94 pfet_05v0 w=10u l=0.5u
vd94 d94 0 -2.5
vg94 g94 0 -0.833333333
vb94 b94 0 2.5
x95 d95 g95 0 b95 pfet_05v0 w=10u l=0.5u
vd95 d95 0 -2.5
vg95 g95 0 -1.25
vb95 b95 0 2.5
x96 d96 g96 0 b96 pfet_05v0 w=10u l=0.5u
vd96 d96 0 -2.5
vg96 g96 0 -1.666666667
vb96 b96 0 2.5
x97 d97 g97 0 b97 pfet_05v0 w=10u l=0.5u
vd97 d97 0 -2.5
vg97 g97 0 -2.083333333
vb97 b97 0 2.5
x98 d98 g98 0 b98 pfet_05v0 w=10u l=0.5u
vd98 d98 0 -2.5
vg98 g98 0 -2.5
vb98 b98 0 2.5
x99 d99 g99 0 b99 pfet_05v0 w=10u l=0.5u
vd99 d99 0 -2.5
vg99 g99 0 -2.916666667
vb99 b99 0 2.5
x100 d100 g100 0 b100 pfet_05v0 w=10u l=0.5u
vd100 d100 0 -2.5
vg100 g100 0 -3.333333333
vb100 b100 0 2.5
x101 d101 g101 0 b101 pfet_05v0 w=10u l=0.5u
vd101 d101 0 -2.5
vg101 g101 0 -3.75
vb101 b101 0 2.5
x102 d102 g102 0 b102 pfet_05v0 w=10u l=0.5u
vd102 d102 0 -2.5
vg102 g102 0 -4.166666667
vb102 b102 0 2.5
x103 d103 g103 0 b103 pfet_05v0 w=10u l=0.5u
vd103 d103 0 -2.5
vg103 g103 0 -4.583333333
vb103 b103 0 2.5
x104 d104 g104 0 b104 pfet_05v0 w=10u l=0.5u
vd104 d104 0 -2.5
vg104 g104 0 -5
vb104 b104 0 2.5
x105 d105 g105 0 b105 pfet_05v0 w=10u l=0.5u
vd105 d105 0 -3.75
vg105 g105 0 0
vb105 b105 0 2.5
x106 d106 g106 0 b106 pfet_05v0 w=10u l=0.5u
vd106 d106 0 -3.75
vg106 g106 0 -0.416666667
vb106 b106 0 2.5
x107 d107 g107 0 b107 pfet_05v0 w=10u l=0.5u
vd107 d107 0 -3.75
vg107 g107 0 -0.833333333
vb107 b107 0 2.5
x108 d108 g108 0 b108 pfet_05v0 w=10u l=0.5u
vd108 d108 0 -3.75
vg108 g108 0 -1.25
vb108 b108 0 2.5
x109 d109 g109 0 b109 pfet_05v0 w=10u l=0.5u
vd109 d109 0 -3.75
vg109 g109 0 -1.666666667
vb109 b109 0 2.5
x110 d110 g110 0 b110 pfet_05v0 w=10u l=0.5u
vd110 d110 0 -3.75
vg110 g110 0 -2.083333333
vb110 b110 0 2.5
x111 d111 g111 0 b111 pfet_05v0 w=10u l=0.5u
vd111 d111 0 -3.75
vg111 g111 0 -2.5
vb111 b111 0 2.5
x112 d112 g112 0 b112 pfet_05v0 w=10u l=0.5u
vd112 d112 0 -3.75
vg112 g112 0 -2.916666667
vb112 b112 0 2.5
x113 d113 g113 0 b113 pfet_05v0 w=10u l=0.5u
vd113 d113 0 -3.75
vg113 g113 0 -3.333333333
vb113 b113 0 2.5
x114 d114 g114 0 b114 pfet_05v0 w=10u l=0.5u
vd114 d114 0 -3.75
vg114 g114 0 -3.75
vb114 b114 0 2.5
x115 d115 g115 0 b115 pfet_05v0 w=10u l=0.5u
vd115 d115 0 -3.75
vg115 g115 0 -4.166666667
vb115 b115 0 2.5
x116 d116 g116 0 b116 pfet_05v0 w=10u l=0.5u
vd116 d116 0 -3.75
vg116 g116 0 -4.583333333
vb116 b116 0 2.5
x117 d117 g117 0 b117 pfet_05v0 w=10u l=0.5u
vd117 d117 0 -3.75
vg117 g117 0 -5
vb117 b117 0 2.5
x118 d118 g118 0 b118 pfet_05v0 w=10u l=0.5u
vd118 d118 0 -5
vg118 g118 0 0
vb118 b118 0 2.5
x119 d119 g119 0 b119 pfet_05v0 w=10u l=0.5u
vd119 d119 0 -5
vg119 g119 0 -0.416666667
vb119 b119 0 2.5
x120 d120 g120 0 b120 pfet_05v0 w=10u l=0.5u
vd120 d120 0 -5
vg120 g120 0 -0.833333333
vb120 b120 0 2.5
x121 d121 g121 0 b121 pfet_05v0 w=10u l=0.5u
vd121 d121 0 -5
vg121 g121 0 -1.25
vb121 b121 0 2.5
x122 d122 g122 0 b122 pfet_05v0 w=10u l=0.5u
vd122 d122 0 -5
vg122 g122 0 -1.666666667
vb122 b122 0 2.5
x123 d123 g123 0 b123 pfet_05v0 w=10u l=0.5u
vd123 d123 0 -5
vg123 g123 0 -2.083333333
vb123 b123 0 2.5
x124 d124 g124 0 b124 pfet_05v0 w=10u l=0.5u
vd124 d124 0 -5
vg124 g124 0 -2.5
vb124 b124 0 2.5
x125 d125 g125 0 b125 pfet_05v0 w=10u l=0.5u
vd125 d125 0 -5
vg125 g125 0 -2.916666667
vb125 b125 0 2.5
x126 d126 g126 0 b126 pfet_05v0 w=10u l=0.5u
vd126 d126 0 -5
vg126 g126 0 -3.333333333
vb126 b126 0 2.5
x127 d127 g127 0 b127 pfet_05v0 w=10u l=0.5u
vd127 d127 0 -5
vg127 g127 0 -3.75
vb127 b127 0 2.5
x128 d128 g128 0 b128 pfet_05v0 w=10u l=0.5u
vd128 d128 0 -5
vg128 g128 0 -4.166666667
vb128 b128 0 2.5
x129 d129 g129 0 b129 pfet_05v0 w=10u l=0.5u
vd129 d129 0 -5
vg129 g129 0 -4.583333333
vb129 b129 0 2.5
x130 d130 g130 0 b130 pfet_05v0 w=10u l=0.5u
vd130 d130 0 -5
vg130 g130 0 -5
vb130 b130 0 2.5
x131 d131 g131 0 b131 pfet_05v0 w=10u l=0.5u
vd131 d131 0 0
vg131 g131 0 0
vb131 b131 0 5
x132 d132 g132 0 b132 pfet_05v0 w=10u l=0.5u
vd132 d132 0 0
vg132 g132 0 -0.416666667
vb132 b132 0 5
x133 d133 g133 0 b133 pfet_05v0 w=10u l=0.5u
vd133 d133 0 0
vg133 g133 0 -0.833333333
vb133 b133 0 5
x134 d134 g134 0 b134 pfet_05v0 w=10u l=0.5u
vd134 d134 0 0
vg134 g134 0 -1.25
vb134 b134 0 5
x135 d135 g135 0 b135 pfet_05v0 w=10u l=0.5u
vd135 d135 0 0
vg135 g135 0 -1.666666667
vb135 b135 0 5
x136 d136 g136 0 b136 pfet_05v0 w=10u l=0.5u
vd136 d136 0 0
vg136 g136 0 -2.083333333
vb136 b136 0 5
x137 d137 g137 0 b137 pfet_05v0 w=10u l=0.5u
vd137 d137 0 0
vg137 g137 0 -2.5
vb137 b137 0 5
x138 d138 g138 0 b138 pfet_05v0 w=10u l=0.5u
vd138 d138 0 0
vg138 g138 0 -2.916666667
vb138 b138 0 5
x139 d139 g139 0 b139 pfet_05v0 w=10u l=0.5u
vd139 d139 0 0
vg139 g139 0 -3.333333333
vb139 b139 0 5
x140 d140 g140 0 b140 pfet_05v0 w=10u l=0.5u
vd140 d140 0 0
vg140 g140 0 -3.75
vb140 b140 0 5
x141 d141 g141 0 b141 pfet_05v0 w=10u l=0.5u
vd141 d141 0 0
vg141 g141 0 -4.166666667
vb141 b141 0 5
x142 d142 g142 0 b142 pfet_05v0 w=10u l=0.5u
vd142 d142 0 0
vg142 g142 0 -4.583333333
vb142 b142 0 5
x143 d143 g143 0 b143 pfet_05v0 w=10u l=0.5u
vd143 d143 0 0
vg143 g143 0 -5
vb143 b143 0 5
x144 d144 g144 0 b144 pfet_05v0 w=10u l=0.5u
vd144 d144 0 -1.25
vg144 g144 0 0
vb144 b144 0 5
x145 d145 g145 0 b145 pfet_05v0 w=10u l=0.5u
vd145 d145 0 -1.25
vg145 g145 0 -0.416666667
vb145 b145 0 5
x146 d146 g146 0 b146 pfet_05v0 w=10u l=0.5u
vd146 d146 0 -1.25
vg146 g146 0 -0.833333333
vb146 b146 0 5
x147 d147 g147 0 b147 pfet_05v0 w=10u l=0.5u
vd147 d147 0 -1.25
vg147 g147 0 -1.25
vb147 b147 0 5
x148 d148 g148 0 b148 pfet_05v0 w=10u l=0.5u
vd148 d148 0 -1.25
vg148 g148 0 -1.666666667
vb148 b148 0 5
x149 d149 g149 0 b149 pfet_05v0 w=10u l=0.5u
vd149 d149 0 -1.25
vg149 g149 0 -2.083333333
vb149 b149 0 5
x150 d150 g150 0 b150 pfet_05v0 w=10u l=0.5u
vd150 d150 0 -1.25
vg150 g150 0 -2.5
vb150 b150 0 5
x151 d151 g151 0 b151 pfet_05v0 w=10u l=0.5u
vd151 d151 0 -1.25
vg151 g151 0 -2.916666667
vb151 b151 0 5
x152 d152 g152 0 b152 pfet_05v0 w=10u l=0.5u
vd152 d152 0 -1.25
vg152 g152 0 -3.333333333
vb152 b152 0 5
x153 d153 g153 0 b153 pfet_05v0 w=10u l=0.5u
vd153 d153 0 -1.25
vg153 g153 0 -3.75
vb153 b153 0 5
x154 d154 g154 0 b154 pfet_05v0 w=10u l=0.5u
vd154 d154 0 -1.25
vg154 g154 0 -4.166666667
vb154 b154 0 5
x155 d155 g155 0 b155 pfet_05v0 w=10u l=0.5u
vd155 d155 0 -1.25
vg155 g155 0 -4.583333333
vb155 b155 0 5
x156 d156 g156 0 b156 pfet_05v0 w=10u l=0.5u
vd156 d156 0 -1.25
vg156 g156 0 -5
vb156 b156 0 5
x157 d157 g157 0 b157 pfet_05v0 w=10u l=0.5u
vd157 d157 0 -2.5
vg157 g157 0 0
vb157 b157 0 5
x158 d158 g158 0 b158 pfet_05v0 w=10u l=0.5u
vd158 d158 0 -2.5
vg158 g158 0 -0.416666667
vb158 b158 0 5
x159 d159 g159 0 b159 pfet_05v0 w=10u l=0.5u
vd159 d159 0 -2.5
vg159 g159 0 -0.833333333
vb159 b159 0 5
x160 d160 g160 0 b160 pfet_05v0 w=10u l=0.5u
vd160 d160 0 -2.5
vg160 g160 0 -1.25
vb160 b160 0 5
x161 d161 g161 0 b161 pfet_05v0 w=10u l=0.5u
vd161 d161 0 -2.5
vg161 g161 0 -1.666666667
vb161 b161 0 5
x162 d162 g162 0 b162 pfet_05v0 w=10u l=0.5u
vd162 d162 0 -2.5
vg162 g162 0 -2.083333333
vb162 b162 0 5
x163 d163 g163 0 b163 pfet_05v0 w=10u l=0.5u
vd163 d163 0 -2.5
vg163 g163 0 -2.5
vb163 b163 0 5
x164 d164 g164 0 b164 pfet_05v0 w=10u l=0.5u
vd164 d164 0 -2.5
vg164 g164 0 -2.916666667
vb164 b164 0 5
x165 d165 g165 0 b165 pfet_05v0 w=10u l=0.5u
vd165 d165 0 -2.5
vg165 g165 0 -3.333333333
vb165 b165 0 5
x166 d166 g166 0 b166 pfet_05v0 w=10u l=0.5u
vd166 d166 0 -2.5
vg166 g166 0 -3.75
vb166 b166 0 5
x167 d167 g167 0 b167 pfet_05v0 w=10u l=0.5u
vd167 d167 0 -2.5
vg167 g167 0 -4.166666667
vb167 b167 0 5
x168 d168 g168 0 b168 pfet_05v0 w=10u l=0.5u
vd168 d168 0 -2.5
vg168 g168 0 -4.583333333
vb168 b168 0 5
x169 d169 g169 0 b169 pfet_05v0 w=10u l=0.5u
vd169 d169 0 -2.5
vg169 g169 0 -5
vb169 b169 0 5
x170 d170 g170 0 b170 pfet_05v0 w=10u l=0.5u
vd170 d170 0 -3.75
vg170 g170 0 0
vb170 b170 0 5
x171 d171 g171 0 b171 pfet_05v0 w=10u l=0.5u
vd171 d171 0 -3.75
vg171 g171 0 -0.416666667
vb171 b171 0 5
x172 d172 g172 0 b172 pfet_05v0 w=10u l=0.5u
vd172 d172 0 -3.75
vg172 g172 0 -0.833333333
vb172 b172 0 5
x173 d173 g173 0 b173 pfet_05v0 w=10u l=0.5u
vd173 d173 0 -3.75
vg173 g173 0 -1.25
vb173 b173 0 5
x174 d174 g174 0 b174 pfet_05v0 w=10u l=0.5u
vd174 d174 0 -3.75
vg174 g174 0 -1.666666667
vb174 b174 0 5
x175 d175 g175 0 b175 pfet_05v0 w=10u l=0.5u
vd175 d175 0 -3.75
vg175 g175 0 -2.083333333
vb175 b175 0 5
x176 d176 g176 0 b176 pfet_05v0 w=10u l=0.5u
vd176 d176 0 -3.75
vg176 g176 0 -2.5
vb176 b176 0 5
x177 d177 g177 0 b177 pfet_05v0 w=10u l=0.5u
vd177 d177 0 -3.75
vg177 g177 0 -2.916666667
vb177 b177 0 5
x178 d178 g178 0 b178 pfet_05v0 w=10u l=0.5u
vd178 d178 0 -3.75
vg178 g178 0 -3.333333333
vb178 b178 0 5
x179 d179 g179 0 b179 pfet_05v0 w=10u l=0.5u
vd179 d179 0 -3.75
vg179 g179 0 -3.75
vb179 b179 0 5
x180 d180 g180 0 b180 pfet_05v0 w=10u l=0.5u
vd180 d180 0 -3.75
vg180 g180 0 -4.166666667
vb180 b180 0 5
x181 d181 g181 0 b181 pfet_05v0 w=10u l=0.5u
vd181 d181 0 -3.75
vg181 g181 0 -4.583333333
vb181 b181 0 5
x182 d182 g182 0 b182 pfet_05v0 w=10u l=0.5u
vd182 d182 0 -3.75
vg182 g182 0 -5
vb182 b182 0 5
x183 d183 g183 0 b183 pfet_05v0 w=10u l=0.5u
vd183 d183 0 -5
vg183 g183 0 0
vb183 b183 0 5
x184 d184 g184 0 b184 pfet_05v0 w=10u l=0.5u
vd184 d184 0 -5
vg184 g184 0 -0.416666667
vb184 b184 0 5
x185 d185 g185 0 b185 pfet_05v0 w=10u l=0.5u
vd185 d185 0 -5
vg185 g185 0 -0.833333333
vb185 b185 0 5
x186 d186 g186 0 b186 pfet_05v0 w=10u l=0.5u
vd186 d186 0 -5
vg186 g186 0 -1.25
vb186 b186 0 5
x187 d187 g187 0 b187 pfet_05v0 w=10u l=0.5u
vd187 d187 0 -5
vg187 g187 0 -1.666666667
vb187 b187 0 5
x188 d188 g188 0 b188 pfet_05v0 w=10u l=0.5u
vd188 d188 0 -5
vg188 g188 0 -2.083333333
vb188 b188 0 5
x189 d189 g189 0 b189 pfet_05v0 w=10u l=0.5u
vd189 d189 0 -5
vg189 g189 0 -2.5
vb189 b189 0 5
x190 d190 g190 0 b190 pfet_05v0 w=10u l=0.5u
vd190 d190 0 -5
vg190 g190 0 -2.916666667
vb190 b190 0 5
x191 d191 g191 0 b191 pfet_05v0 w=10u l=0.5u
vd191 d191 0 -5
vg191 g191 0 -3.333333333
vb191 b191 0 5
x192 d192 g192 0 b192 pfet_05v0 w=10u l=0.5u
vd192 d192 0 -5
vg192 g192 0 -3.75
vb192 b192 0 5
x193 d193 g193 0 b193 pfet_05v0 w=10u l=0.5u
vd193 d193 0 -5
vg193 g193 0 -4.166666667
vb193 b193 0 5
x194 d194 g194 0 b194 pfet_05v0 w=10u l=0.5u
vd194 d194 0 -5
vg194 g194 0 -4.583333333
vb194 b194 0 5
x195 d195 g195 0 b195 pfet_05v0 w=10u l=0.5u
vd195 d195 0 -5
vg195 g195 0 -5
vb195 b195 0 5
