* The pinned sky130 `pfet_01v8_lvt` device at the `tt` corner and 125 C: the default
* grid of docs/models.md at the default geometry of the `device-oracle` catalogue,
* 1 um by 0.35 um. The grid follows the nominal supply of the device, 1.8 V, and its
* polarity: the gate in 13 steps from 0 V to the supply, the drain in
* 5 steps from 0 V to the supply; the body takes
* 3 steps from 0 V to the reverse bias of the supply; the body outermost, then the drain, then the gate;
* 195 instances.
* The model-card reader (`capsaicin-modelcard`) selects the corner section and the bin
* and evaluates the bin's expressions and geometry terms.
* The nine quantities use the docs/models.md tolerance and floors. The deck needs
* `CAPSAICIN_PDK_SKY130` and is skipped without it.
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp 125
* observe: @m.x1.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x1.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x1.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x1.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x1.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x1.msky130_fd_pr__pfet_01v8_lvt[id] @m.x1.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x1.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x1.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x2.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x2.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x2.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x2.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x2.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x2.msky130_fd_pr__pfet_01v8_lvt[id] @m.x2.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x2.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x2.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x3.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x3.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x3.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x3.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x3.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x3.msky130_fd_pr__pfet_01v8_lvt[id] @m.x3.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x3.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x3.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x4.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x4.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x4.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x4.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x4.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x4.msky130_fd_pr__pfet_01v8_lvt[id] @m.x4.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x4.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x4.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x5.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x5.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x5.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x5.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x5.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x5.msky130_fd_pr__pfet_01v8_lvt[id] @m.x5.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x5.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x5.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x6.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x6.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x6.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x6.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x6.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x6.msky130_fd_pr__pfet_01v8_lvt[id] @m.x6.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x6.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x6.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x7.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x7.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x7.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x7.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x7.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x7.msky130_fd_pr__pfet_01v8_lvt[id] @m.x7.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x7.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x7.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x8.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x8.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x8.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x8.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x8.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x8.msky130_fd_pr__pfet_01v8_lvt[id] @m.x8.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x8.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x8.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x9.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x9.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x9.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x9.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x9.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x9.msky130_fd_pr__pfet_01v8_lvt[id] @m.x9.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x9.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x9.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x10.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x10.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x10.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x10.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x10.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x10.msky130_fd_pr__pfet_01v8_lvt[id] @m.x10.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x10.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x10.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x11.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x11.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x11.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x11.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x11.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x11.msky130_fd_pr__pfet_01v8_lvt[id] @m.x11.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x11.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x11.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x12.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x12.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x12.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x12.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x12.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x12.msky130_fd_pr__pfet_01v8_lvt[id] @m.x12.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x12.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x12.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x13.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x13.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x13.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x13.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x13.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x13.msky130_fd_pr__pfet_01v8_lvt[id] @m.x13.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x13.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x13.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x14.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x14.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x14.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x14.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x14.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x14.msky130_fd_pr__pfet_01v8_lvt[id] @m.x14.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x14.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x14.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x15.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x15.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x15.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x15.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x15.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x15.msky130_fd_pr__pfet_01v8_lvt[id] @m.x15.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x15.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x15.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x16.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x16.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x16.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x16.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x16.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x16.msky130_fd_pr__pfet_01v8_lvt[id] @m.x16.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x16.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x16.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x17.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x17.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x17.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x17.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x17.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x17.msky130_fd_pr__pfet_01v8_lvt[id] @m.x17.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x17.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x17.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x18.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x18.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x18.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x18.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x18.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x18.msky130_fd_pr__pfet_01v8_lvt[id] @m.x18.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x18.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x18.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x19.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x19.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x19.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x19.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x19.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x19.msky130_fd_pr__pfet_01v8_lvt[id] @m.x19.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x19.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x19.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x20.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x20.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x20.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x20.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x20.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x20.msky130_fd_pr__pfet_01v8_lvt[id] @m.x20.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x20.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x20.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x21.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x21.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x21.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x21.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x21.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x21.msky130_fd_pr__pfet_01v8_lvt[id] @m.x21.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x21.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x21.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x22.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x22.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x22.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x22.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x22.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x22.msky130_fd_pr__pfet_01v8_lvt[id] @m.x22.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x22.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x22.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x23.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x23.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x23.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x23.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x23.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x23.msky130_fd_pr__pfet_01v8_lvt[id] @m.x23.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x23.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x23.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x24.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x24.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x24.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x24.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x24.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x24.msky130_fd_pr__pfet_01v8_lvt[id] @m.x24.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x24.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x24.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x25.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x25.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x25.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x25.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x25.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x25.msky130_fd_pr__pfet_01v8_lvt[id] @m.x25.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x25.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x25.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x26.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x26.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x26.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x26.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x26.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x26.msky130_fd_pr__pfet_01v8_lvt[id] @m.x26.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x26.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x26.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x27.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x27.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x27.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x27.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x27.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x27.msky130_fd_pr__pfet_01v8_lvt[id] @m.x27.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x27.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x27.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x28.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x28.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x28.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x28.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x28.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x28.msky130_fd_pr__pfet_01v8_lvt[id] @m.x28.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x28.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x28.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x29.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x29.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x29.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x29.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x29.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x29.msky130_fd_pr__pfet_01v8_lvt[id] @m.x29.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x29.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x29.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x30.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x30.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x30.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x30.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x30.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x30.msky130_fd_pr__pfet_01v8_lvt[id] @m.x30.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x30.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x30.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x31.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x31.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x31.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x31.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x31.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x31.msky130_fd_pr__pfet_01v8_lvt[id] @m.x31.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x31.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x31.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x32.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x32.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x32.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x32.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x32.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x32.msky130_fd_pr__pfet_01v8_lvt[id] @m.x32.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x32.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x32.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x33.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x33.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x33.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x33.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x33.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x33.msky130_fd_pr__pfet_01v8_lvt[id] @m.x33.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x33.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x33.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x34.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x34.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x34.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x34.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x34.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x34.msky130_fd_pr__pfet_01v8_lvt[id] @m.x34.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x34.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x34.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x35.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x35.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x35.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x35.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x35.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x35.msky130_fd_pr__pfet_01v8_lvt[id] @m.x35.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x35.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x35.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x36.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x36.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x36.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x36.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x36.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x36.msky130_fd_pr__pfet_01v8_lvt[id] @m.x36.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x36.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x36.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x37.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x37.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x37.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x37.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x37.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x37.msky130_fd_pr__pfet_01v8_lvt[id] @m.x37.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x37.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x37.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x38.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x38.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x38.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x38.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x38.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x38.msky130_fd_pr__pfet_01v8_lvt[id] @m.x38.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x38.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x38.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x39.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x39.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x39.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x39.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x39.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x39.msky130_fd_pr__pfet_01v8_lvt[id] @m.x39.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x39.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x39.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x40.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x40.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x40.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x40.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x40.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x40.msky130_fd_pr__pfet_01v8_lvt[id] @m.x40.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x40.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x40.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x41.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x41.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x41.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x41.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x41.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x41.msky130_fd_pr__pfet_01v8_lvt[id] @m.x41.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x41.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x41.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x42.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x42.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x42.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x42.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x42.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x42.msky130_fd_pr__pfet_01v8_lvt[id] @m.x42.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x42.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x42.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x43.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x43.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x43.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x43.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x43.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x43.msky130_fd_pr__pfet_01v8_lvt[id] @m.x43.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x43.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x43.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x44.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x44.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x44.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x44.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x44.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x44.msky130_fd_pr__pfet_01v8_lvt[id] @m.x44.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x44.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x44.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x45.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x45.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x45.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x45.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x45.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x45.msky130_fd_pr__pfet_01v8_lvt[id] @m.x45.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x45.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x45.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x46.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x46.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x46.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x46.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x46.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x46.msky130_fd_pr__pfet_01v8_lvt[id] @m.x46.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x46.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x46.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x47.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x47.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x47.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x47.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x47.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x47.msky130_fd_pr__pfet_01v8_lvt[id] @m.x47.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x47.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x47.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x48.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x48.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x48.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x48.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x48.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x48.msky130_fd_pr__pfet_01v8_lvt[id] @m.x48.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x48.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x48.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x49.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x49.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x49.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x49.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x49.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x49.msky130_fd_pr__pfet_01v8_lvt[id] @m.x49.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x49.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x49.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x50.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x50.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x50.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x50.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x50.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x50.msky130_fd_pr__pfet_01v8_lvt[id] @m.x50.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x50.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x50.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x51.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x51.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x51.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x51.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x51.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x51.msky130_fd_pr__pfet_01v8_lvt[id] @m.x51.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x51.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x51.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x52.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x52.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x52.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x52.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x52.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x52.msky130_fd_pr__pfet_01v8_lvt[id] @m.x52.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x52.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x52.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x53.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x53.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x53.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x53.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x53.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x53.msky130_fd_pr__pfet_01v8_lvt[id] @m.x53.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x53.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x53.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x54.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x54.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x54.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x54.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x54.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x54.msky130_fd_pr__pfet_01v8_lvt[id] @m.x54.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x54.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x54.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x55.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x55.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x55.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x55.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x55.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x55.msky130_fd_pr__pfet_01v8_lvt[id] @m.x55.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x55.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x55.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x56.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x56.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x56.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x56.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x56.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x56.msky130_fd_pr__pfet_01v8_lvt[id] @m.x56.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x56.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x56.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x57.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x57.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x57.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x57.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x57.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x57.msky130_fd_pr__pfet_01v8_lvt[id] @m.x57.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x57.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x57.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x58.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x58.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x58.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x58.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x58.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x58.msky130_fd_pr__pfet_01v8_lvt[id] @m.x58.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x58.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x58.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x59.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x59.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x59.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x59.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x59.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x59.msky130_fd_pr__pfet_01v8_lvt[id] @m.x59.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x59.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x59.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x60.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x60.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x60.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x60.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x60.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x60.msky130_fd_pr__pfet_01v8_lvt[id] @m.x60.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x60.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x60.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x61.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x61.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x61.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x61.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x61.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x61.msky130_fd_pr__pfet_01v8_lvt[id] @m.x61.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x61.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x61.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x62.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x62.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x62.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x62.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x62.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x62.msky130_fd_pr__pfet_01v8_lvt[id] @m.x62.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x62.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x62.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x63.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x63.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x63.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x63.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x63.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x63.msky130_fd_pr__pfet_01v8_lvt[id] @m.x63.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x63.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x63.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x64.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x64.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x64.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x64.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x64.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x64.msky130_fd_pr__pfet_01v8_lvt[id] @m.x64.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x64.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x64.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x65.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x65.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x65.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x65.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x65.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x65.msky130_fd_pr__pfet_01v8_lvt[id] @m.x65.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x65.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x65.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x66.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x66.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x66.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x66.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x66.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x66.msky130_fd_pr__pfet_01v8_lvt[id] @m.x66.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x66.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x66.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x67.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x67.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x67.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x67.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x67.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x67.msky130_fd_pr__pfet_01v8_lvt[id] @m.x67.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x67.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x67.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x68.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x68.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x68.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x68.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x68.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x68.msky130_fd_pr__pfet_01v8_lvt[id] @m.x68.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x68.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x68.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x69.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x69.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x69.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x69.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x69.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x69.msky130_fd_pr__pfet_01v8_lvt[id] @m.x69.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x69.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x69.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x70.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x70.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x70.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x70.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x70.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x70.msky130_fd_pr__pfet_01v8_lvt[id] @m.x70.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x70.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x70.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x71.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x71.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x71.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x71.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x71.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x71.msky130_fd_pr__pfet_01v8_lvt[id] @m.x71.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x71.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x71.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x72.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x72.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x72.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x72.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x72.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x72.msky130_fd_pr__pfet_01v8_lvt[id] @m.x72.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x72.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x72.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x73.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x73.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x73.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x73.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x73.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x73.msky130_fd_pr__pfet_01v8_lvt[id] @m.x73.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x73.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x73.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x74.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x74.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x74.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x74.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x74.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x74.msky130_fd_pr__pfet_01v8_lvt[id] @m.x74.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x74.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x74.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x75.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x75.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x75.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x75.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x75.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x75.msky130_fd_pr__pfet_01v8_lvt[id] @m.x75.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x75.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x75.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x76.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x76.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x76.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x76.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x76.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x76.msky130_fd_pr__pfet_01v8_lvt[id] @m.x76.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x76.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x76.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x77.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x77.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x77.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x77.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x77.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x77.msky130_fd_pr__pfet_01v8_lvt[id] @m.x77.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x77.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x77.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x78.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x78.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x78.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x78.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x78.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x78.msky130_fd_pr__pfet_01v8_lvt[id] @m.x78.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x78.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x78.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x79.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x79.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x79.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x79.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x79.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x79.msky130_fd_pr__pfet_01v8_lvt[id] @m.x79.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x79.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x79.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x80.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x80.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x80.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x80.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x80.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x80.msky130_fd_pr__pfet_01v8_lvt[id] @m.x80.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x80.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x80.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x81.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x81.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x81.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x81.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x81.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x81.msky130_fd_pr__pfet_01v8_lvt[id] @m.x81.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x81.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x81.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x82.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x82.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x82.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x82.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x82.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x82.msky130_fd_pr__pfet_01v8_lvt[id] @m.x82.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x82.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x82.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x83.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x83.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x83.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x83.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x83.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x83.msky130_fd_pr__pfet_01v8_lvt[id] @m.x83.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x83.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x83.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x84.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x84.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x84.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x84.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x84.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x84.msky130_fd_pr__pfet_01v8_lvt[id] @m.x84.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x84.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x84.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x85.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x85.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x85.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x85.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x85.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x85.msky130_fd_pr__pfet_01v8_lvt[id] @m.x85.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x85.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x85.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x86.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x86.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x86.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x86.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x86.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x86.msky130_fd_pr__pfet_01v8_lvt[id] @m.x86.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x86.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x86.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x87.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x87.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x87.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x87.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x87.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x87.msky130_fd_pr__pfet_01v8_lvt[id] @m.x87.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x87.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x87.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x88.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x88.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x88.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x88.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x88.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x88.msky130_fd_pr__pfet_01v8_lvt[id] @m.x88.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x88.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x88.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x89.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x89.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x89.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x89.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x89.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x89.msky130_fd_pr__pfet_01v8_lvt[id] @m.x89.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x89.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x89.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x90.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x90.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x90.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x90.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x90.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x90.msky130_fd_pr__pfet_01v8_lvt[id] @m.x90.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x90.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x90.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x91.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x91.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x91.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x91.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x91.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x91.msky130_fd_pr__pfet_01v8_lvt[id] @m.x91.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x91.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x91.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x92.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x92.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x92.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x92.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x92.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x92.msky130_fd_pr__pfet_01v8_lvt[id] @m.x92.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x92.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x92.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x93.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x93.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x93.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x93.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x93.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x93.msky130_fd_pr__pfet_01v8_lvt[id] @m.x93.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x93.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x93.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x94.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x94.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x94.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x94.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x94.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x94.msky130_fd_pr__pfet_01v8_lvt[id] @m.x94.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x94.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x94.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x95.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x95.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x95.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x95.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x95.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x95.msky130_fd_pr__pfet_01v8_lvt[id] @m.x95.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x95.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x95.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x96.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x96.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x96.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x96.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x96.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x96.msky130_fd_pr__pfet_01v8_lvt[id] @m.x96.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x96.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x96.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x97.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x97.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x97.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x97.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x97.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x97.msky130_fd_pr__pfet_01v8_lvt[id] @m.x97.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x97.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x97.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x98.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x98.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x98.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x98.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x98.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x98.msky130_fd_pr__pfet_01v8_lvt[id] @m.x98.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x98.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x98.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x99.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x99.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x99.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x99.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x99.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x99.msky130_fd_pr__pfet_01v8_lvt[id] @m.x99.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x99.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x99.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x100.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x100.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x100.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x100.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x100.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x100.msky130_fd_pr__pfet_01v8_lvt[id] @m.x100.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x100.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x100.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x101.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x101.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x101.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x101.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x101.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x101.msky130_fd_pr__pfet_01v8_lvt[id] @m.x101.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x101.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x101.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x102.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x102.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x102.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x102.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x102.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x102.msky130_fd_pr__pfet_01v8_lvt[id] @m.x102.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x102.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x102.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x103.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x103.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x103.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x103.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x103.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x103.msky130_fd_pr__pfet_01v8_lvt[id] @m.x103.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x103.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x103.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x104.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x104.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x104.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x104.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x104.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x104.msky130_fd_pr__pfet_01v8_lvt[id] @m.x104.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x104.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x104.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x105.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x105.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x105.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x105.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x105.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x105.msky130_fd_pr__pfet_01v8_lvt[id] @m.x105.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x105.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x105.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x106.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x106.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x106.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x106.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x106.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x106.msky130_fd_pr__pfet_01v8_lvt[id] @m.x106.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x106.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x106.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x107.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x107.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x107.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x107.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x107.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x107.msky130_fd_pr__pfet_01v8_lvt[id] @m.x107.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x107.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x107.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x108.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x108.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x108.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x108.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x108.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x108.msky130_fd_pr__pfet_01v8_lvt[id] @m.x108.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x108.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x108.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x109.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x109.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x109.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x109.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x109.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x109.msky130_fd_pr__pfet_01v8_lvt[id] @m.x109.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x109.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x109.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x110.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x110.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x110.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x110.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x110.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x110.msky130_fd_pr__pfet_01v8_lvt[id] @m.x110.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x110.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x110.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x111.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x111.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x111.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x111.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x111.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x111.msky130_fd_pr__pfet_01v8_lvt[id] @m.x111.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x111.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x111.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x112.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x112.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x112.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x112.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x112.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x112.msky130_fd_pr__pfet_01v8_lvt[id] @m.x112.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x112.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x112.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x113.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x113.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x113.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x113.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x113.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x113.msky130_fd_pr__pfet_01v8_lvt[id] @m.x113.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x113.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x113.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x114.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x114.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x114.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x114.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x114.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x114.msky130_fd_pr__pfet_01v8_lvt[id] @m.x114.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x114.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x114.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x115.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x115.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x115.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x115.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x115.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x115.msky130_fd_pr__pfet_01v8_lvt[id] @m.x115.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x115.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x115.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x116.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x116.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x116.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x116.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x116.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x116.msky130_fd_pr__pfet_01v8_lvt[id] @m.x116.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x116.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x116.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x117.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x117.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x117.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x117.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x117.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x117.msky130_fd_pr__pfet_01v8_lvt[id] @m.x117.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x117.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x117.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x118.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x118.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x118.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x118.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x118.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x118.msky130_fd_pr__pfet_01v8_lvt[id] @m.x118.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x118.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x118.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x119.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x119.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x119.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x119.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x119.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x119.msky130_fd_pr__pfet_01v8_lvt[id] @m.x119.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x119.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x119.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x120.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x120.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x120.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x120.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x120.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x120.msky130_fd_pr__pfet_01v8_lvt[id] @m.x120.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x120.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x120.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x121.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x121.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x121.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x121.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x121.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x121.msky130_fd_pr__pfet_01v8_lvt[id] @m.x121.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x121.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x121.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x122.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x122.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x122.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x122.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x122.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x122.msky130_fd_pr__pfet_01v8_lvt[id] @m.x122.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x122.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x122.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x123.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x123.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x123.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x123.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x123.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x123.msky130_fd_pr__pfet_01v8_lvt[id] @m.x123.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x123.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x123.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x124.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x124.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x124.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x124.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x124.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x124.msky130_fd_pr__pfet_01v8_lvt[id] @m.x124.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x124.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x124.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x125.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x125.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x125.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x125.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x125.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x125.msky130_fd_pr__pfet_01v8_lvt[id] @m.x125.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x125.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x125.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x126.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x126.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x126.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x126.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x126.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x126.msky130_fd_pr__pfet_01v8_lvt[id] @m.x126.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x126.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x126.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x127.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x127.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x127.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x127.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x127.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x127.msky130_fd_pr__pfet_01v8_lvt[id] @m.x127.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x127.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x127.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x128.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x128.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x128.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x128.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x128.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x128.msky130_fd_pr__pfet_01v8_lvt[id] @m.x128.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x128.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x128.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x129.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x129.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x129.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x129.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x129.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x129.msky130_fd_pr__pfet_01v8_lvt[id] @m.x129.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x129.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x129.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x130.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x130.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x130.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x130.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x130.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x130.msky130_fd_pr__pfet_01v8_lvt[id] @m.x130.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x130.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x130.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x131.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x131.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x131.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x131.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x131.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x131.msky130_fd_pr__pfet_01v8_lvt[id] @m.x131.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x131.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x131.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x132.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x132.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x132.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x132.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x132.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x132.msky130_fd_pr__pfet_01v8_lvt[id] @m.x132.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x132.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x132.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x133.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x133.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x133.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x133.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x133.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x133.msky130_fd_pr__pfet_01v8_lvt[id] @m.x133.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x133.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x133.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x134.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x134.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x134.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x134.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x134.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x134.msky130_fd_pr__pfet_01v8_lvt[id] @m.x134.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x134.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x134.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x135.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x135.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x135.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x135.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x135.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x135.msky130_fd_pr__pfet_01v8_lvt[id] @m.x135.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x135.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x135.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x136.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x136.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x136.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x136.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x136.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x136.msky130_fd_pr__pfet_01v8_lvt[id] @m.x136.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x136.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x136.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x137.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x137.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x137.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x137.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x137.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x137.msky130_fd_pr__pfet_01v8_lvt[id] @m.x137.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x137.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x137.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x138.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x138.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x138.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x138.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x138.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x138.msky130_fd_pr__pfet_01v8_lvt[id] @m.x138.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x138.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x138.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x139.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x139.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x139.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x139.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x139.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x139.msky130_fd_pr__pfet_01v8_lvt[id] @m.x139.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x139.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x139.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x140.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x140.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x140.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x140.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x140.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x140.msky130_fd_pr__pfet_01v8_lvt[id] @m.x140.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x140.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x140.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x141.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x141.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x141.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x141.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x141.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x141.msky130_fd_pr__pfet_01v8_lvt[id] @m.x141.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x141.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x141.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x142.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x142.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x142.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x142.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x142.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x142.msky130_fd_pr__pfet_01v8_lvt[id] @m.x142.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x142.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x142.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x143.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x143.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x143.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x143.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x143.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x143.msky130_fd_pr__pfet_01v8_lvt[id] @m.x143.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x143.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x143.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x144.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x144.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x144.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x144.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x144.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x144.msky130_fd_pr__pfet_01v8_lvt[id] @m.x144.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x144.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x144.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x145.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x145.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x145.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x145.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x145.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x145.msky130_fd_pr__pfet_01v8_lvt[id] @m.x145.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x145.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x145.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x146.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x146.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x146.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x146.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x146.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x146.msky130_fd_pr__pfet_01v8_lvt[id] @m.x146.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x146.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x146.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x147.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x147.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x147.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x147.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x147.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x147.msky130_fd_pr__pfet_01v8_lvt[id] @m.x147.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x147.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x147.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x148.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x148.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x148.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x148.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x148.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x148.msky130_fd_pr__pfet_01v8_lvt[id] @m.x148.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x148.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x148.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x149.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x149.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x149.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x149.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x149.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x149.msky130_fd_pr__pfet_01v8_lvt[id] @m.x149.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x149.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x149.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x150.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x150.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x150.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x150.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x150.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x150.msky130_fd_pr__pfet_01v8_lvt[id] @m.x150.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x150.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x150.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x151.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x151.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x151.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x151.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x151.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x151.msky130_fd_pr__pfet_01v8_lvt[id] @m.x151.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x151.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x151.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x152.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x152.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x152.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x152.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x152.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x152.msky130_fd_pr__pfet_01v8_lvt[id] @m.x152.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x152.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x152.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x153.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x153.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x153.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x153.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x153.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x153.msky130_fd_pr__pfet_01v8_lvt[id] @m.x153.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x153.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x153.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x154.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x154.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x154.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x154.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x154.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x154.msky130_fd_pr__pfet_01v8_lvt[id] @m.x154.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x154.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x154.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x155.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x155.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x155.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x155.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x155.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x155.msky130_fd_pr__pfet_01v8_lvt[id] @m.x155.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x155.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x155.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x156.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x156.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x156.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x156.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x156.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x156.msky130_fd_pr__pfet_01v8_lvt[id] @m.x156.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x156.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x156.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x157.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x157.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x157.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x157.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x157.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x157.msky130_fd_pr__pfet_01v8_lvt[id] @m.x157.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x157.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x157.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x158.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x158.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x158.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x158.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x158.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x158.msky130_fd_pr__pfet_01v8_lvt[id] @m.x158.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x158.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x158.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x159.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x159.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x159.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x159.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x159.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x159.msky130_fd_pr__pfet_01v8_lvt[id] @m.x159.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x159.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x159.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x160.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x160.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x160.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x160.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x160.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x160.msky130_fd_pr__pfet_01v8_lvt[id] @m.x160.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x160.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x160.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x161.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x161.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x161.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x161.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x161.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x161.msky130_fd_pr__pfet_01v8_lvt[id] @m.x161.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x161.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x161.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x162.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x162.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x162.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x162.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x162.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x162.msky130_fd_pr__pfet_01v8_lvt[id] @m.x162.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x162.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x162.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x163.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x163.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x163.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x163.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x163.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x163.msky130_fd_pr__pfet_01v8_lvt[id] @m.x163.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x163.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x163.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x164.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x164.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x164.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x164.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x164.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x164.msky130_fd_pr__pfet_01v8_lvt[id] @m.x164.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x164.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x164.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x165.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x165.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x165.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x165.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x165.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x165.msky130_fd_pr__pfet_01v8_lvt[id] @m.x165.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x165.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x165.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x166.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x166.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x166.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x166.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x166.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x166.msky130_fd_pr__pfet_01v8_lvt[id] @m.x166.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x166.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x166.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x167.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x167.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x167.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x167.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x167.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x167.msky130_fd_pr__pfet_01v8_lvt[id] @m.x167.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x167.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x167.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x168.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x168.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x168.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x168.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x168.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x168.msky130_fd_pr__pfet_01v8_lvt[id] @m.x168.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x168.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x168.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x169.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x169.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x169.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x169.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x169.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x169.msky130_fd_pr__pfet_01v8_lvt[id] @m.x169.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x169.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x169.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x170.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x170.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x170.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x170.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x170.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x170.msky130_fd_pr__pfet_01v8_lvt[id] @m.x170.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x170.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x170.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x171.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x171.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x171.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x171.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x171.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x171.msky130_fd_pr__pfet_01v8_lvt[id] @m.x171.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x171.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x171.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x172.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x172.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x172.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x172.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x172.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x172.msky130_fd_pr__pfet_01v8_lvt[id] @m.x172.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x172.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x172.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x173.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x173.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x173.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x173.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x173.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x173.msky130_fd_pr__pfet_01v8_lvt[id] @m.x173.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x173.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x173.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x174.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x174.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x174.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x174.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x174.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x174.msky130_fd_pr__pfet_01v8_lvt[id] @m.x174.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x174.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x174.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x175.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x175.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x175.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x175.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x175.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x175.msky130_fd_pr__pfet_01v8_lvt[id] @m.x175.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x175.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x175.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x176.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x176.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x176.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x176.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x176.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x176.msky130_fd_pr__pfet_01v8_lvt[id] @m.x176.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x176.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x176.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x177.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x177.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x177.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x177.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x177.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x177.msky130_fd_pr__pfet_01v8_lvt[id] @m.x177.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x177.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x177.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x178.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x178.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x178.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x178.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x178.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x178.msky130_fd_pr__pfet_01v8_lvt[id] @m.x178.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x178.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x178.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x179.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x179.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x179.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x179.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x179.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x179.msky130_fd_pr__pfet_01v8_lvt[id] @m.x179.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x179.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x179.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x180.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x180.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x180.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x180.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x180.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x180.msky130_fd_pr__pfet_01v8_lvt[id] @m.x180.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x180.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x180.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x181.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x181.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x181.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x181.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x181.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x181.msky130_fd_pr__pfet_01v8_lvt[id] @m.x181.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x181.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x181.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x182.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x182.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x182.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x182.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x182.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x182.msky130_fd_pr__pfet_01v8_lvt[id] @m.x182.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x182.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x182.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x183.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x183.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x183.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x183.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x183.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x183.msky130_fd_pr__pfet_01v8_lvt[id] @m.x183.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x183.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x183.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x184.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x184.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x184.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x184.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x184.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x184.msky130_fd_pr__pfet_01v8_lvt[id] @m.x184.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x184.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x184.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x185.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x185.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x185.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x185.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x185.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x185.msky130_fd_pr__pfet_01v8_lvt[id] @m.x185.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x185.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x185.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x186.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x186.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x186.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x186.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x186.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x186.msky130_fd_pr__pfet_01v8_lvt[id] @m.x186.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x186.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x186.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x187.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x187.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x187.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x187.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x187.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x187.msky130_fd_pr__pfet_01v8_lvt[id] @m.x187.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x187.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x187.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x188.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x188.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x188.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x188.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x188.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x188.msky130_fd_pr__pfet_01v8_lvt[id] @m.x188.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x188.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x188.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x189.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x189.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x189.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x189.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x189.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x189.msky130_fd_pr__pfet_01v8_lvt[id] @m.x189.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x189.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x189.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x190.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x190.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x190.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x190.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x190.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x190.msky130_fd_pr__pfet_01v8_lvt[id] @m.x190.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x190.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x190.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x191.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x191.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x191.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x191.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x191.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x191.msky130_fd_pr__pfet_01v8_lvt[id] @m.x191.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x191.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x191.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x192.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x192.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x192.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x192.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x192.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x192.msky130_fd_pr__pfet_01v8_lvt[id] @m.x192.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x192.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x192.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x193.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x193.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x193.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x193.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x193.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x193.msky130_fd_pr__pfet_01v8_lvt[id] @m.x193.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x193.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x193.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x194.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x194.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x194.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x194.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x194.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x194.msky130_fd_pr__pfet_01v8_lvt[id] @m.x194.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x194.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x194.msky130_fd_pr__pfet_01v8_lvt[gmbs] @m.x195.msky130_fd_pr__pfet_01v8_lvt[vth] @m.x195.msky130_fd_pr__pfet_01v8_lvt[vgsteff] @m.x195.msky130_fd_pr__pfet_01v8_lvt[vdsat] @m.x195.msky130_fd_pr__pfet_01v8_lvt[vdseff] @m.x195.msky130_fd_pr__pfet_01v8_lvt[isub] @m.x195.msky130_fd_pr__pfet_01v8_lvt[id] @m.x195.msky130_fd_pr__pfet_01v8_lvt[gm] @m.x195.msky130_fd_pr__pfet_01v8_lvt[gds] @m.x195.msky130_fd_pr__pfet_01v8_lvt[gmbs]
* reltol: 1e-3
x1 d1 g1 0 b1 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd1 d1 0 0
vg1 g1 0 0
vb1 b1 0 0
x2 d2 g2 0 b2 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd2 d2 0 0
vg2 g2 0 -0.15
vb2 b2 0 0
x3 d3 g3 0 b3 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd3 d3 0 0
vg3 g3 0 -0.3
vb3 b3 0 0
x4 d4 g4 0 b4 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd4 d4 0 0
vg4 g4 0 -0.45
vb4 b4 0 0
x5 d5 g5 0 b5 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd5 d5 0 0
vg5 g5 0 -0.6
vb5 b5 0 0
x6 d6 g6 0 b6 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd6 d6 0 0
vg6 g6 0 -0.75
vb6 b6 0 0
x7 d7 g7 0 b7 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd7 d7 0 0
vg7 g7 0 -0.9
vb7 b7 0 0
x8 d8 g8 0 b8 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd8 d8 0 0
vg8 g8 0 -1.05
vb8 b8 0 0
x9 d9 g9 0 b9 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd9 d9 0 0
vg9 g9 0 -1.2
vb9 b9 0 0
x10 d10 g10 0 b10 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd10 d10 0 0
vg10 g10 0 -1.35
vb10 b10 0 0
x11 d11 g11 0 b11 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd11 d11 0 0
vg11 g11 0 -1.5
vb11 b11 0 0
x12 d12 g12 0 b12 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd12 d12 0 0
vg12 g12 0 -1.65
vb12 b12 0 0
x13 d13 g13 0 b13 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd13 d13 0 0
vg13 g13 0 -1.8
vb13 b13 0 0
x14 d14 g14 0 b14 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd14 d14 0 -0.45
vg14 g14 0 0
vb14 b14 0 0
x15 d15 g15 0 b15 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd15 d15 0 -0.45
vg15 g15 0 -0.15
vb15 b15 0 0
x16 d16 g16 0 b16 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd16 d16 0 -0.45
vg16 g16 0 -0.3
vb16 b16 0 0
x17 d17 g17 0 b17 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd17 d17 0 -0.45
vg17 g17 0 -0.45
vb17 b17 0 0
x18 d18 g18 0 b18 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd18 d18 0 -0.45
vg18 g18 0 -0.6
vb18 b18 0 0
x19 d19 g19 0 b19 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd19 d19 0 -0.45
vg19 g19 0 -0.75
vb19 b19 0 0
x20 d20 g20 0 b20 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd20 d20 0 -0.45
vg20 g20 0 -0.9
vb20 b20 0 0
x21 d21 g21 0 b21 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd21 d21 0 -0.45
vg21 g21 0 -1.05
vb21 b21 0 0
x22 d22 g22 0 b22 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd22 d22 0 -0.45
vg22 g22 0 -1.2
vb22 b22 0 0
x23 d23 g23 0 b23 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd23 d23 0 -0.45
vg23 g23 0 -1.35
vb23 b23 0 0
x24 d24 g24 0 b24 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd24 d24 0 -0.45
vg24 g24 0 -1.5
vb24 b24 0 0
x25 d25 g25 0 b25 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd25 d25 0 -0.45
vg25 g25 0 -1.65
vb25 b25 0 0
x26 d26 g26 0 b26 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd26 d26 0 -0.45
vg26 g26 0 -1.8
vb26 b26 0 0
x27 d27 g27 0 b27 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd27 d27 0 -0.9
vg27 g27 0 0
vb27 b27 0 0
x28 d28 g28 0 b28 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd28 d28 0 -0.9
vg28 g28 0 -0.15
vb28 b28 0 0
x29 d29 g29 0 b29 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd29 d29 0 -0.9
vg29 g29 0 -0.3
vb29 b29 0 0
x30 d30 g30 0 b30 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd30 d30 0 -0.9
vg30 g30 0 -0.45
vb30 b30 0 0
x31 d31 g31 0 b31 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd31 d31 0 -0.9
vg31 g31 0 -0.6
vb31 b31 0 0
x32 d32 g32 0 b32 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd32 d32 0 -0.9
vg32 g32 0 -0.75
vb32 b32 0 0
x33 d33 g33 0 b33 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd33 d33 0 -0.9
vg33 g33 0 -0.9
vb33 b33 0 0
x34 d34 g34 0 b34 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd34 d34 0 -0.9
vg34 g34 0 -1.05
vb34 b34 0 0
x35 d35 g35 0 b35 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd35 d35 0 -0.9
vg35 g35 0 -1.2
vb35 b35 0 0
x36 d36 g36 0 b36 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd36 d36 0 -0.9
vg36 g36 0 -1.35
vb36 b36 0 0
x37 d37 g37 0 b37 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd37 d37 0 -0.9
vg37 g37 0 -1.5
vb37 b37 0 0
x38 d38 g38 0 b38 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd38 d38 0 -0.9
vg38 g38 0 -1.65
vb38 b38 0 0
x39 d39 g39 0 b39 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd39 d39 0 -0.9
vg39 g39 0 -1.8
vb39 b39 0 0
x40 d40 g40 0 b40 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd40 d40 0 -1.35
vg40 g40 0 0
vb40 b40 0 0
x41 d41 g41 0 b41 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd41 d41 0 -1.35
vg41 g41 0 -0.15
vb41 b41 0 0
x42 d42 g42 0 b42 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd42 d42 0 -1.35
vg42 g42 0 -0.3
vb42 b42 0 0
x43 d43 g43 0 b43 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd43 d43 0 -1.35
vg43 g43 0 -0.45
vb43 b43 0 0
x44 d44 g44 0 b44 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd44 d44 0 -1.35
vg44 g44 0 -0.6
vb44 b44 0 0
x45 d45 g45 0 b45 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd45 d45 0 -1.35
vg45 g45 0 -0.75
vb45 b45 0 0
x46 d46 g46 0 b46 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd46 d46 0 -1.35
vg46 g46 0 -0.9
vb46 b46 0 0
x47 d47 g47 0 b47 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd47 d47 0 -1.35
vg47 g47 0 -1.05
vb47 b47 0 0
x48 d48 g48 0 b48 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd48 d48 0 -1.35
vg48 g48 0 -1.2
vb48 b48 0 0
x49 d49 g49 0 b49 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd49 d49 0 -1.35
vg49 g49 0 -1.35
vb49 b49 0 0
x50 d50 g50 0 b50 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd50 d50 0 -1.35
vg50 g50 0 -1.5
vb50 b50 0 0
x51 d51 g51 0 b51 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd51 d51 0 -1.35
vg51 g51 0 -1.65
vb51 b51 0 0
x52 d52 g52 0 b52 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd52 d52 0 -1.35
vg52 g52 0 -1.8
vb52 b52 0 0
x53 d53 g53 0 b53 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd53 d53 0 -1.8
vg53 g53 0 0
vb53 b53 0 0
x54 d54 g54 0 b54 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd54 d54 0 -1.8
vg54 g54 0 -0.15
vb54 b54 0 0
x55 d55 g55 0 b55 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd55 d55 0 -1.8
vg55 g55 0 -0.3
vb55 b55 0 0
x56 d56 g56 0 b56 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd56 d56 0 -1.8
vg56 g56 0 -0.45
vb56 b56 0 0
x57 d57 g57 0 b57 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd57 d57 0 -1.8
vg57 g57 0 -0.6
vb57 b57 0 0
x58 d58 g58 0 b58 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd58 d58 0 -1.8
vg58 g58 0 -0.75
vb58 b58 0 0
x59 d59 g59 0 b59 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd59 d59 0 -1.8
vg59 g59 0 -0.9
vb59 b59 0 0
x60 d60 g60 0 b60 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd60 d60 0 -1.8
vg60 g60 0 -1.05
vb60 b60 0 0
x61 d61 g61 0 b61 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd61 d61 0 -1.8
vg61 g61 0 -1.2
vb61 b61 0 0
x62 d62 g62 0 b62 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd62 d62 0 -1.8
vg62 g62 0 -1.35
vb62 b62 0 0
x63 d63 g63 0 b63 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd63 d63 0 -1.8
vg63 g63 0 -1.5
vb63 b63 0 0
x64 d64 g64 0 b64 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd64 d64 0 -1.8
vg64 g64 0 -1.65
vb64 b64 0 0
x65 d65 g65 0 b65 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd65 d65 0 -1.8
vg65 g65 0 -1.8
vb65 b65 0 0
x66 d66 g66 0 b66 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd66 d66 0 0
vg66 g66 0 0
vb66 b66 0 0.9
x67 d67 g67 0 b67 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd67 d67 0 0
vg67 g67 0 -0.15
vb67 b67 0 0.9
x68 d68 g68 0 b68 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd68 d68 0 0
vg68 g68 0 -0.3
vb68 b68 0 0.9
x69 d69 g69 0 b69 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd69 d69 0 0
vg69 g69 0 -0.45
vb69 b69 0 0.9
x70 d70 g70 0 b70 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd70 d70 0 0
vg70 g70 0 -0.6
vb70 b70 0 0.9
x71 d71 g71 0 b71 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd71 d71 0 0
vg71 g71 0 -0.75
vb71 b71 0 0.9
x72 d72 g72 0 b72 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd72 d72 0 0
vg72 g72 0 -0.9
vb72 b72 0 0.9
x73 d73 g73 0 b73 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd73 d73 0 0
vg73 g73 0 -1.05
vb73 b73 0 0.9
x74 d74 g74 0 b74 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd74 d74 0 0
vg74 g74 0 -1.2
vb74 b74 0 0.9
x75 d75 g75 0 b75 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd75 d75 0 0
vg75 g75 0 -1.35
vb75 b75 0 0.9
x76 d76 g76 0 b76 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd76 d76 0 0
vg76 g76 0 -1.5
vb76 b76 0 0.9
x77 d77 g77 0 b77 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd77 d77 0 0
vg77 g77 0 -1.65
vb77 b77 0 0.9
x78 d78 g78 0 b78 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd78 d78 0 0
vg78 g78 0 -1.8
vb78 b78 0 0.9
x79 d79 g79 0 b79 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd79 d79 0 -0.45
vg79 g79 0 0
vb79 b79 0 0.9
x80 d80 g80 0 b80 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd80 d80 0 -0.45
vg80 g80 0 -0.15
vb80 b80 0 0.9
x81 d81 g81 0 b81 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd81 d81 0 -0.45
vg81 g81 0 -0.3
vb81 b81 0 0.9
x82 d82 g82 0 b82 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd82 d82 0 -0.45
vg82 g82 0 -0.45
vb82 b82 0 0.9
x83 d83 g83 0 b83 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd83 d83 0 -0.45
vg83 g83 0 -0.6
vb83 b83 0 0.9
x84 d84 g84 0 b84 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd84 d84 0 -0.45
vg84 g84 0 -0.75
vb84 b84 0 0.9
x85 d85 g85 0 b85 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd85 d85 0 -0.45
vg85 g85 0 -0.9
vb85 b85 0 0.9
x86 d86 g86 0 b86 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd86 d86 0 -0.45
vg86 g86 0 -1.05
vb86 b86 0 0.9
x87 d87 g87 0 b87 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd87 d87 0 -0.45
vg87 g87 0 -1.2
vb87 b87 0 0.9
x88 d88 g88 0 b88 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd88 d88 0 -0.45
vg88 g88 0 -1.35
vb88 b88 0 0.9
x89 d89 g89 0 b89 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd89 d89 0 -0.45
vg89 g89 0 -1.5
vb89 b89 0 0.9
x90 d90 g90 0 b90 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd90 d90 0 -0.45
vg90 g90 0 -1.65
vb90 b90 0 0.9
x91 d91 g91 0 b91 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd91 d91 0 -0.45
vg91 g91 0 -1.8
vb91 b91 0 0.9
x92 d92 g92 0 b92 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd92 d92 0 -0.9
vg92 g92 0 0
vb92 b92 0 0.9
x93 d93 g93 0 b93 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd93 d93 0 -0.9
vg93 g93 0 -0.15
vb93 b93 0 0.9
x94 d94 g94 0 b94 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd94 d94 0 -0.9
vg94 g94 0 -0.3
vb94 b94 0 0.9
x95 d95 g95 0 b95 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd95 d95 0 -0.9
vg95 g95 0 -0.45
vb95 b95 0 0.9
x96 d96 g96 0 b96 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd96 d96 0 -0.9
vg96 g96 0 -0.6
vb96 b96 0 0.9
x97 d97 g97 0 b97 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd97 d97 0 -0.9
vg97 g97 0 -0.75
vb97 b97 0 0.9
x98 d98 g98 0 b98 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd98 d98 0 -0.9
vg98 g98 0 -0.9
vb98 b98 0 0.9
x99 d99 g99 0 b99 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd99 d99 0 -0.9
vg99 g99 0 -1.05
vb99 b99 0 0.9
x100 d100 g100 0 b100 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd100 d100 0 -0.9
vg100 g100 0 -1.2
vb100 b100 0 0.9
x101 d101 g101 0 b101 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd101 d101 0 -0.9
vg101 g101 0 -1.35
vb101 b101 0 0.9
x102 d102 g102 0 b102 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd102 d102 0 -0.9
vg102 g102 0 -1.5
vb102 b102 0 0.9
x103 d103 g103 0 b103 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd103 d103 0 -0.9
vg103 g103 0 -1.65
vb103 b103 0 0.9
x104 d104 g104 0 b104 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd104 d104 0 -0.9
vg104 g104 0 -1.8
vb104 b104 0 0.9
x105 d105 g105 0 b105 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd105 d105 0 -1.35
vg105 g105 0 0
vb105 b105 0 0.9
x106 d106 g106 0 b106 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd106 d106 0 -1.35
vg106 g106 0 -0.15
vb106 b106 0 0.9
x107 d107 g107 0 b107 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd107 d107 0 -1.35
vg107 g107 0 -0.3
vb107 b107 0 0.9
x108 d108 g108 0 b108 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd108 d108 0 -1.35
vg108 g108 0 -0.45
vb108 b108 0 0.9
x109 d109 g109 0 b109 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd109 d109 0 -1.35
vg109 g109 0 -0.6
vb109 b109 0 0.9
x110 d110 g110 0 b110 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd110 d110 0 -1.35
vg110 g110 0 -0.75
vb110 b110 0 0.9
x111 d111 g111 0 b111 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd111 d111 0 -1.35
vg111 g111 0 -0.9
vb111 b111 0 0.9
x112 d112 g112 0 b112 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd112 d112 0 -1.35
vg112 g112 0 -1.05
vb112 b112 0 0.9
x113 d113 g113 0 b113 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd113 d113 0 -1.35
vg113 g113 0 -1.2
vb113 b113 0 0.9
x114 d114 g114 0 b114 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd114 d114 0 -1.35
vg114 g114 0 -1.35
vb114 b114 0 0.9
x115 d115 g115 0 b115 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd115 d115 0 -1.35
vg115 g115 0 -1.5
vb115 b115 0 0.9
x116 d116 g116 0 b116 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd116 d116 0 -1.35
vg116 g116 0 -1.65
vb116 b116 0 0.9
x117 d117 g117 0 b117 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd117 d117 0 -1.35
vg117 g117 0 -1.8
vb117 b117 0 0.9
x118 d118 g118 0 b118 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd118 d118 0 -1.8
vg118 g118 0 0
vb118 b118 0 0.9
x119 d119 g119 0 b119 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd119 d119 0 -1.8
vg119 g119 0 -0.15
vb119 b119 0 0.9
x120 d120 g120 0 b120 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd120 d120 0 -1.8
vg120 g120 0 -0.3
vb120 b120 0 0.9
x121 d121 g121 0 b121 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd121 d121 0 -1.8
vg121 g121 0 -0.45
vb121 b121 0 0.9
x122 d122 g122 0 b122 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd122 d122 0 -1.8
vg122 g122 0 -0.6
vb122 b122 0 0.9
x123 d123 g123 0 b123 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd123 d123 0 -1.8
vg123 g123 0 -0.75
vb123 b123 0 0.9
x124 d124 g124 0 b124 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd124 d124 0 -1.8
vg124 g124 0 -0.9
vb124 b124 0 0.9
x125 d125 g125 0 b125 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd125 d125 0 -1.8
vg125 g125 0 -1.05
vb125 b125 0 0.9
x126 d126 g126 0 b126 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd126 d126 0 -1.8
vg126 g126 0 -1.2
vb126 b126 0 0.9
x127 d127 g127 0 b127 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd127 d127 0 -1.8
vg127 g127 0 -1.35
vb127 b127 0 0.9
x128 d128 g128 0 b128 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd128 d128 0 -1.8
vg128 g128 0 -1.5
vb128 b128 0 0.9
x129 d129 g129 0 b129 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd129 d129 0 -1.8
vg129 g129 0 -1.65
vb129 b129 0 0.9
x130 d130 g130 0 b130 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd130 d130 0 -1.8
vg130 g130 0 -1.8
vb130 b130 0 0.9
x131 d131 g131 0 b131 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd131 d131 0 0
vg131 g131 0 0
vb131 b131 0 1.8
x132 d132 g132 0 b132 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd132 d132 0 0
vg132 g132 0 -0.15
vb132 b132 0 1.8
x133 d133 g133 0 b133 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd133 d133 0 0
vg133 g133 0 -0.3
vb133 b133 0 1.8
x134 d134 g134 0 b134 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd134 d134 0 0
vg134 g134 0 -0.45
vb134 b134 0 1.8
x135 d135 g135 0 b135 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd135 d135 0 0
vg135 g135 0 -0.6
vb135 b135 0 1.8
x136 d136 g136 0 b136 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd136 d136 0 0
vg136 g136 0 -0.75
vb136 b136 0 1.8
x137 d137 g137 0 b137 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd137 d137 0 0
vg137 g137 0 -0.9
vb137 b137 0 1.8
x138 d138 g138 0 b138 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd138 d138 0 0
vg138 g138 0 -1.05
vb138 b138 0 1.8
x139 d139 g139 0 b139 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd139 d139 0 0
vg139 g139 0 -1.2
vb139 b139 0 1.8
x140 d140 g140 0 b140 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd140 d140 0 0
vg140 g140 0 -1.35
vb140 b140 0 1.8
x141 d141 g141 0 b141 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd141 d141 0 0
vg141 g141 0 -1.5
vb141 b141 0 1.8
x142 d142 g142 0 b142 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd142 d142 0 0
vg142 g142 0 -1.65
vb142 b142 0 1.8
x143 d143 g143 0 b143 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd143 d143 0 0
vg143 g143 0 -1.8
vb143 b143 0 1.8
x144 d144 g144 0 b144 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd144 d144 0 -0.45
vg144 g144 0 0
vb144 b144 0 1.8
x145 d145 g145 0 b145 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd145 d145 0 -0.45
vg145 g145 0 -0.15
vb145 b145 0 1.8
x146 d146 g146 0 b146 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd146 d146 0 -0.45
vg146 g146 0 -0.3
vb146 b146 0 1.8
x147 d147 g147 0 b147 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd147 d147 0 -0.45
vg147 g147 0 -0.45
vb147 b147 0 1.8
x148 d148 g148 0 b148 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd148 d148 0 -0.45
vg148 g148 0 -0.6
vb148 b148 0 1.8
x149 d149 g149 0 b149 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd149 d149 0 -0.45
vg149 g149 0 -0.75
vb149 b149 0 1.8
x150 d150 g150 0 b150 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd150 d150 0 -0.45
vg150 g150 0 -0.9
vb150 b150 0 1.8
x151 d151 g151 0 b151 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd151 d151 0 -0.45
vg151 g151 0 -1.05
vb151 b151 0 1.8
x152 d152 g152 0 b152 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd152 d152 0 -0.45
vg152 g152 0 -1.2
vb152 b152 0 1.8
x153 d153 g153 0 b153 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd153 d153 0 -0.45
vg153 g153 0 -1.35
vb153 b153 0 1.8
x154 d154 g154 0 b154 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd154 d154 0 -0.45
vg154 g154 0 -1.5
vb154 b154 0 1.8
x155 d155 g155 0 b155 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd155 d155 0 -0.45
vg155 g155 0 -1.65
vb155 b155 0 1.8
x156 d156 g156 0 b156 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd156 d156 0 -0.45
vg156 g156 0 -1.8
vb156 b156 0 1.8
x157 d157 g157 0 b157 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd157 d157 0 -0.9
vg157 g157 0 0
vb157 b157 0 1.8
x158 d158 g158 0 b158 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd158 d158 0 -0.9
vg158 g158 0 -0.15
vb158 b158 0 1.8
x159 d159 g159 0 b159 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd159 d159 0 -0.9
vg159 g159 0 -0.3
vb159 b159 0 1.8
x160 d160 g160 0 b160 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd160 d160 0 -0.9
vg160 g160 0 -0.45
vb160 b160 0 1.8
x161 d161 g161 0 b161 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd161 d161 0 -0.9
vg161 g161 0 -0.6
vb161 b161 0 1.8
x162 d162 g162 0 b162 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd162 d162 0 -0.9
vg162 g162 0 -0.75
vb162 b162 0 1.8
x163 d163 g163 0 b163 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd163 d163 0 -0.9
vg163 g163 0 -0.9
vb163 b163 0 1.8
x164 d164 g164 0 b164 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd164 d164 0 -0.9
vg164 g164 0 -1.05
vb164 b164 0 1.8
x165 d165 g165 0 b165 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd165 d165 0 -0.9
vg165 g165 0 -1.2
vb165 b165 0 1.8
x166 d166 g166 0 b166 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd166 d166 0 -0.9
vg166 g166 0 -1.35
vb166 b166 0 1.8
x167 d167 g167 0 b167 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd167 d167 0 -0.9
vg167 g167 0 -1.5
vb167 b167 0 1.8
x168 d168 g168 0 b168 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd168 d168 0 -0.9
vg168 g168 0 -1.65
vb168 b168 0 1.8
x169 d169 g169 0 b169 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd169 d169 0 -0.9
vg169 g169 0 -1.8
vb169 b169 0 1.8
x170 d170 g170 0 b170 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd170 d170 0 -1.35
vg170 g170 0 0
vb170 b170 0 1.8
x171 d171 g171 0 b171 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd171 d171 0 -1.35
vg171 g171 0 -0.15
vb171 b171 0 1.8
x172 d172 g172 0 b172 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd172 d172 0 -1.35
vg172 g172 0 -0.3
vb172 b172 0 1.8
x173 d173 g173 0 b173 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd173 d173 0 -1.35
vg173 g173 0 -0.45
vb173 b173 0 1.8
x174 d174 g174 0 b174 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd174 d174 0 -1.35
vg174 g174 0 -0.6
vb174 b174 0 1.8
x175 d175 g175 0 b175 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd175 d175 0 -1.35
vg175 g175 0 -0.75
vb175 b175 0 1.8
x176 d176 g176 0 b176 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd176 d176 0 -1.35
vg176 g176 0 -0.9
vb176 b176 0 1.8
x177 d177 g177 0 b177 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd177 d177 0 -1.35
vg177 g177 0 -1.05
vb177 b177 0 1.8
x178 d178 g178 0 b178 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd178 d178 0 -1.35
vg178 g178 0 -1.2
vb178 b178 0 1.8
x179 d179 g179 0 b179 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd179 d179 0 -1.35
vg179 g179 0 -1.35
vb179 b179 0 1.8
x180 d180 g180 0 b180 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd180 d180 0 -1.35
vg180 g180 0 -1.5
vb180 b180 0 1.8
x181 d181 g181 0 b181 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd181 d181 0 -1.35
vg181 g181 0 -1.65
vb181 b181 0 1.8
x182 d182 g182 0 b182 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd182 d182 0 -1.35
vg182 g182 0 -1.8
vb182 b182 0 1.8
x183 d183 g183 0 b183 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd183 d183 0 -1.8
vg183 g183 0 0
vb183 b183 0 1.8
x184 d184 g184 0 b184 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd184 d184 0 -1.8
vg184 g184 0 -0.15
vb184 b184 0 1.8
x185 d185 g185 0 b185 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd185 d185 0 -1.8
vg185 g185 0 -0.3
vb185 b185 0 1.8
x186 d186 g186 0 b186 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd186 d186 0 -1.8
vg186 g186 0 -0.45
vb186 b186 0 1.8
x187 d187 g187 0 b187 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd187 d187 0 -1.8
vg187 g187 0 -0.6
vb187 b187 0 1.8
x188 d188 g188 0 b188 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd188 d188 0 -1.8
vg188 g188 0 -0.75
vb188 b188 0 1.8
x189 d189 g189 0 b189 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd189 d189 0 -1.8
vg189 g189 0 -0.9
vb189 b189 0 1.8
x190 d190 g190 0 b190 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd190 d190 0 -1.8
vg190 g190 0 -1.05
vb190 b190 0 1.8
x191 d191 g191 0 b191 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd191 d191 0 -1.8
vg191 g191 0 -1.2
vb191 b191 0 1.8
x192 d192 g192 0 b192 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd192 d192 0 -1.8
vg192 g192 0 -1.35
vb192 b192 0 1.8
x193 d193 g193 0 b193 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd193 d193 0 -1.8
vg193 g193 0 -1.5
vb193 b193 0 1.8
x194 d194 g194 0 b194 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd194 d194 0 -1.8
vg194 g194 0 -1.65
vb194 b194 0 1.8
x195 d195 g195 0 b195 sky130_fd_pr__pfet_01v8_lvt w=1 l=0.35
vd195 d195 0 -1.8
vg195 g195 0 -1.8
vb195 b195 0 1.8
