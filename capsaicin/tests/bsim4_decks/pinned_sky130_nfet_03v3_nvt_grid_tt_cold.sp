* The pinned sky130 `nfet_03v3_nvt` device at the `tt` corner and -40 C: the default
* grid of docs/models.md at the default geometry of the `device-oracle` catalogue,
* 1 um by 0.5 um. The grid follows the nominal supply of the device, 3.3 V, and its
* polarity: the gate in 13 steps from 0 V to the supply, the drain in
* 5 steps from 0 V to the supply; the body takes
* 3 steps from 0 V to the reverse bias of the supply; the body outermost, then the drain, then the gate;
* 195 instances.
* The model-card reader (`capsaicin-modelcard`) selects the corner section and the bin
* and evaluates the bin's expressions and geometry terms.
* The nine quantities use the docs/models.md tolerance and floors. The deck needs
* `CAPSAICIN_PDK_SKY130` and is skipped without it.
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp -40
* observe: @m.x1.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x1.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x1.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x1.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x1.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x1.msky130_fd_pr__nfet_03v3_nvt[id] @m.x1.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x1.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x1.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x2.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x2.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x2.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x2.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x2.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x2.msky130_fd_pr__nfet_03v3_nvt[id] @m.x2.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x2.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x2.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x3.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x3.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x3.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x3.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x3.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x3.msky130_fd_pr__nfet_03v3_nvt[id] @m.x3.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x3.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x3.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x4.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x4.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x4.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x4.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x4.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x4.msky130_fd_pr__nfet_03v3_nvt[id] @m.x4.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x4.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x4.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x5.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x5.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x5.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x5.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x5.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x5.msky130_fd_pr__nfet_03v3_nvt[id] @m.x5.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x5.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x5.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x6.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x6.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x6.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x6.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x6.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x6.msky130_fd_pr__nfet_03v3_nvt[id] @m.x6.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x6.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x6.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x7.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x7.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x7.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x7.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x7.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x7.msky130_fd_pr__nfet_03v3_nvt[id] @m.x7.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x7.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x7.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x8.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x8.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x8.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x8.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x8.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x8.msky130_fd_pr__nfet_03v3_nvt[id] @m.x8.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x8.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x8.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x9.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x9.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x9.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x9.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x9.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x9.msky130_fd_pr__nfet_03v3_nvt[id] @m.x9.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x9.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x9.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x10.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x10.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x10.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x10.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x10.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x10.msky130_fd_pr__nfet_03v3_nvt[id] @m.x10.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x10.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x10.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x11.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x11.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x11.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x11.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x11.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x11.msky130_fd_pr__nfet_03v3_nvt[id] @m.x11.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x11.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x11.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x12.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x12.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x12.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x12.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x12.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x12.msky130_fd_pr__nfet_03v3_nvt[id] @m.x12.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x12.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x12.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x13.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x13.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x13.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x13.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x13.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x13.msky130_fd_pr__nfet_03v3_nvt[id] @m.x13.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x13.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x13.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x14.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x14.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x14.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x14.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x14.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x14.msky130_fd_pr__nfet_03v3_nvt[id] @m.x14.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x14.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x14.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x15.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x15.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x15.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x15.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x15.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x15.msky130_fd_pr__nfet_03v3_nvt[id] @m.x15.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x15.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x15.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x16.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x16.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x16.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x16.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x16.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x16.msky130_fd_pr__nfet_03v3_nvt[id] @m.x16.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x16.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x16.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x17.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x17.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x17.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x17.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x17.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x17.msky130_fd_pr__nfet_03v3_nvt[id] @m.x17.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x17.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x17.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x18.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x18.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x18.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x18.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x18.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x18.msky130_fd_pr__nfet_03v3_nvt[id] @m.x18.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x18.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x18.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x19.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x19.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x19.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x19.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x19.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x19.msky130_fd_pr__nfet_03v3_nvt[id] @m.x19.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x19.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x19.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x20.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x20.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x20.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x20.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x20.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x20.msky130_fd_pr__nfet_03v3_nvt[id] @m.x20.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x20.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x20.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x21.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x21.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x21.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x21.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x21.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x21.msky130_fd_pr__nfet_03v3_nvt[id] @m.x21.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x21.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x21.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x22.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x22.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x22.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x22.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x22.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x22.msky130_fd_pr__nfet_03v3_nvt[id] @m.x22.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x22.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x22.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x23.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x23.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x23.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x23.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x23.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x23.msky130_fd_pr__nfet_03v3_nvt[id] @m.x23.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x23.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x23.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x24.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x24.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x24.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x24.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x24.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x24.msky130_fd_pr__nfet_03v3_nvt[id] @m.x24.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x24.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x24.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x25.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x25.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x25.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x25.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x25.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x25.msky130_fd_pr__nfet_03v3_nvt[id] @m.x25.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x25.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x25.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x26.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x26.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x26.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x26.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x26.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x26.msky130_fd_pr__nfet_03v3_nvt[id] @m.x26.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x26.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x26.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x27.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x27.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x27.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x27.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x27.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x27.msky130_fd_pr__nfet_03v3_nvt[id] @m.x27.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x27.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x27.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x28.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x28.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x28.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x28.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x28.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x28.msky130_fd_pr__nfet_03v3_nvt[id] @m.x28.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x28.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x28.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x29.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x29.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x29.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x29.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x29.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x29.msky130_fd_pr__nfet_03v3_nvt[id] @m.x29.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x29.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x29.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x30.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x30.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x30.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x30.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x30.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x30.msky130_fd_pr__nfet_03v3_nvt[id] @m.x30.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x30.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x30.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x31.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x31.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x31.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x31.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x31.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x31.msky130_fd_pr__nfet_03v3_nvt[id] @m.x31.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x31.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x31.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x32.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x32.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x32.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x32.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x32.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x32.msky130_fd_pr__nfet_03v3_nvt[id] @m.x32.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x32.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x32.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x33.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x33.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x33.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x33.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x33.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x33.msky130_fd_pr__nfet_03v3_nvt[id] @m.x33.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x33.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x33.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x34.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x34.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x34.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x34.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x34.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x34.msky130_fd_pr__nfet_03v3_nvt[id] @m.x34.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x34.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x34.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x35.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x35.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x35.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x35.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x35.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x35.msky130_fd_pr__nfet_03v3_nvt[id] @m.x35.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x35.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x35.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x36.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x36.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x36.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x36.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x36.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x36.msky130_fd_pr__nfet_03v3_nvt[id] @m.x36.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x36.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x36.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x37.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x37.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x37.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x37.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x37.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x37.msky130_fd_pr__nfet_03v3_nvt[id] @m.x37.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x37.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x37.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x38.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x38.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x38.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x38.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x38.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x38.msky130_fd_pr__nfet_03v3_nvt[id] @m.x38.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x38.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x38.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x39.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x39.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x39.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x39.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x39.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x39.msky130_fd_pr__nfet_03v3_nvt[id] @m.x39.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x39.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x39.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x40.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x40.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x40.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x40.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x40.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x40.msky130_fd_pr__nfet_03v3_nvt[id] @m.x40.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x40.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x40.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x41.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x41.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x41.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x41.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x41.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x41.msky130_fd_pr__nfet_03v3_nvt[id] @m.x41.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x41.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x41.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x42.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x42.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x42.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x42.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x42.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x42.msky130_fd_pr__nfet_03v3_nvt[id] @m.x42.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x42.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x42.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x43.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x43.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x43.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x43.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x43.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x43.msky130_fd_pr__nfet_03v3_nvt[id] @m.x43.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x43.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x43.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x44.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x44.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x44.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x44.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x44.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x44.msky130_fd_pr__nfet_03v3_nvt[id] @m.x44.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x44.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x44.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x45.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x45.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x45.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x45.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x45.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x45.msky130_fd_pr__nfet_03v3_nvt[id] @m.x45.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x45.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x45.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x46.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x46.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x46.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x46.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x46.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x46.msky130_fd_pr__nfet_03v3_nvt[id] @m.x46.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x46.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x46.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x47.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x47.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x47.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x47.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x47.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x47.msky130_fd_pr__nfet_03v3_nvt[id] @m.x47.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x47.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x47.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x48.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x48.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x48.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x48.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x48.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x48.msky130_fd_pr__nfet_03v3_nvt[id] @m.x48.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x48.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x48.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x49.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x49.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x49.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x49.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x49.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x49.msky130_fd_pr__nfet_03v3_nvt[id] @m.x49.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x49.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x49.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x50.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x50.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x50.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x50.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x50.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x50.msky130_fd_pr__nfet_03v3_nvt[id] @m.x50.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x50.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x50.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x51.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x51.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x51.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x51.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x51.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x51.msky130_fd_pr__nfet_03v3_nvt[id] @m.x51.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x51.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x51.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x52.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x52.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x52.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x52.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x52.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x52.msky130_fd_pr__nfet_03v3_nvt[id] @m.x52.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x52.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x52.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x53.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x53.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x53.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x53.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x53.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x53.msky130_fd_pr__nfet_03v3_nvt[id] @m.x53.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x53.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x53.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x54.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x54.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x54.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x54.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x54.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x54.msky130_fd_pr__nfet_03v3_nvt[id] @m.x54.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x54.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x54.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x55.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x55.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x55.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x55.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x55.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x55.msky130_fd_pr__nfet_03v3_nvt[id] @m.x55.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x55.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x55.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x56.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x56.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x56.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x56.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x56.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x56.msky130_fd_pr__nfet_03v3_nvt[id] @m.x56.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x56.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x56.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x57.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x57.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x57.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x57.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x57.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x57.msky130_fd_pr__nfet_03v3_nvt[id] @m.x57.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x57.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x57.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x58.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x58.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x58.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x58.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x58.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x58.msky130_fd_pr__nfet_03v3_nvt[id] @m.x58.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x58.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x58.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x59.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x59.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x59.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x59.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x59.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x59.msky130_fd_pr__nfet_03v3_nvt[id] @m.x59.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x59.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x59.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x60.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x60.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x60.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x60.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x60.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x60.msky130_fd_pr__nfet_03v3_nvt[id] @m.x60.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x60.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x60.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x61.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x61.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x61.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x61.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x61.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x61.msky130_fd_pr__nfet_03v3_nvt[id] @m.x61.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x61.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x61.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x62.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x62.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x62.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x62.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x62.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x62.msky130_fd_pr__nfet_03v3_nvt[id] @m.x62.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x62.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x62.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x63.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x63.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x63.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x63.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x63.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x63.msky130_fd_pr__nfet_03v3_nvt[id] @m.x63.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x63.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x63.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x64.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x64.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x64.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x64.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x64.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x64.msky130_fd_pr__nfet_03v3_nvt[id] @m.x64.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x64.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x64.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x65.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x65.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x65.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x65.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x65.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x65.msky130_fd_pr__nfet_03v3_nvt[id] @m.x65.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x65.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x65.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x66.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x66.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x66.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x66.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x66.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x66.msky130_fd_pr__nfet_03v3_nvt[id] @m.x66.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x66.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x66.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x67.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x67.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x67.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x67.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x67.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x67.msky130_fd_pr__nfet_03v3_nvt[id] @m.x67.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x67.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x67.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x68.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x68.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x68.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x68.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x68.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x68.msky130_fd_pr__nfet_03v3_nvt[id] @m.x68.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x68.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x68.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x69.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x69.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x69.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x69.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x69.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x69.msky130_fd_pr__nfet_03v3_nvt[id] @m.x69.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x69.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x69.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x70.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x70.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x70.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x70.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x70.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x70.msky130_fd_pr__nfet_03v3_nvt[id] @m.x70.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x70.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x70.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x71.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x71.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x71.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x71.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x71.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x71.msky130_fd_pr__nfet_03v3_nvt[id] @m.x71.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x71.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x71.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x72.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x72.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x72.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x72.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x72.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x72.msky130_fd_pr__nfet_03v3_nvt[id] @m.x72.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x72.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x72.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x73.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x73.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x73.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x73.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x73.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x73.msky130_fd_pr__nfet_03v3_nvt[id] @m.x73.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x73.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x73.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x74.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x74.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x74.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x74.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x74.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x74.msky130_fd_pr__nfet_03v3_nvt[id] @m.x74.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x74.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x74.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x75.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x75.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x75.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x75.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x75.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x75.msky130_fd_pr__nfet_03v3_nvt[id] @m.x75.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x75.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x75.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x76.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x76.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x76.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x76.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x76.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x76.msky130_fd_pr__nfet_03v3_nvt[id] @m.x76.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x76.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x76.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x77.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x77.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x77.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x77.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x77.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x77.msky130_fd_pr__nfet_03v3_nvt[id] @m.x77.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x77.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x77.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x78.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x78.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x78.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x78.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x78.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x78.msky130_fd_pr__nfet_03v3_nvt[id] @m.x78.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x78.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x78.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x79.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x79.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x79.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x79.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x79.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x79.msky130_fd_pr__nfet_03v3_nvt[id] @m.x79.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x79.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x79.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x80.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x80.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x80.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x80.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x80.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x80.msky130_fd_pr__nfet_03v3_nvt[id] @m.x80.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x80.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x80.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x81.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x81.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x81.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x81.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x81.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x81.msky130_fd_pr__nfet_03v3_nvt[id] @m.x81.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x81.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x81.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x82.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x82.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x82.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x82.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x82.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x82.msky130_fd_pr__nfet_03v3_nvt[id] @m.x82.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x82.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x82.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x83.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x83.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x83.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x83.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x83.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x83.msky130_fd_pr__nfet_03v3_nvt[id] @m.x83.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x83.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x83.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x84.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x84.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x84.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x84.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x84.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x84.msky130_fd_pr__nfet_03v3_nvt[id] @m.x84.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x84.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x84.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x85.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x85.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x85.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x85.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x85.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x85.msky130_fd_pr__nfet_03v3_nvt[id] @m.x85.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x85.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x85.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x86.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x86.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x86.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x86.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x86.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x86.msky130_fd_pr__nfet_03v3_nvt[id] @m.x86.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x86.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x86.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x87.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x87.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x87.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x87.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x87.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x87.msky130_fd_pr__nfet_03v3_nvt[id] @m.x87.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x87.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x87.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x88.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x88.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x88.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x88.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x88.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x88.msky130_fd_pr__nfet_03v3_nvt[id] @m.x88.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x88.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x88.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x89.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x89.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x89.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x89.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x89.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x89.msky130_fd_pr__nfet_03v3_nvt[id] @m.x89.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x89.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x89.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x90.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x90.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x90.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x90.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x90.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x90.msky130_fd_pr__nfet_03v3_nvt[id] @m.x90.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x90.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x90.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x91.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x91.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x91.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x91.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x91.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x91.msky130_fd_pr__nfet_03v3_nvt[id] @m.x91.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x91.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x91.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x92.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x92.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x92.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x92.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x92.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x92.msky130_fd_pr__nfet_03v3_nvt[id] @m.x92.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x92.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x92.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x93.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x93.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x93.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x93.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x93.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x93.msky130_fd_pr__nfet_03v3_nvt[id] @m.x93.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x93.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x93.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x94.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x94.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x94.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x94.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x94.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x94.msky130_fd_pr__nfet_03v3_nvt[id] @m.x94.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x94.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x94.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x95.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x95.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x95.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x95.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x95.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x95.msky130_fd_pr__nfet_03v3_nvt[id] @m.x95.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x95.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x95.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x96.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x96.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x96.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x96.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x96.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x96.msky130_fd_pr__nfet_03v3_nvt[id] @m.x96.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x96.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x96.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x97.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x97.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x97.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x97.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x97.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x97.msky130_fd_pr__nfet_03v3_nvt[id] @m.x97.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x97.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x97.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x98.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x98.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x98.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x98.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x98.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x98.msky130_fd_pr__nfet_03v3_nvt[id] @m.x98.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x98.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x98.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x99.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x99.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x99.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x99.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x99.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x99.msky130_fd_pr__nfet_03v3_nvt[id] @m.x99.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x99.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x99.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x100.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x100.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x100.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x100.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x100.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x100.msky130_fd_pr__nfet_03v3_nvt[id] @m.x100.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x100.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x100.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x101.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x101.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x101.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x101.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x101.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x101.msky130_fd_pr__nfet_03v3_nvt[id] @m.x101.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x101.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x101.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x102.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x102.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x102.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x102.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x102.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x102.msky130_fd_pr__nfet_03v3_nvt[id] @m.x102.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x102.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x102.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x103.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x103.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x103.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x103.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x103.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x103.msky130_fd_pr__nfet_03v3_nvt[id] @m.x103.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x103.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x103.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x104.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x104.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x104.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x104.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x104.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x104.msky130_fd_pr__nfet_03v3_nvt[id] @m.x104.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x104.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x104.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x105.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x105.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x105.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x105.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x105.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x105.msky130_fd_pr__nfet_03v3_nvt[id] @m.x105.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x105.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x105.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x106.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x106.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x106.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x106.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x106.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x106.msky130_fd_pr__nfet_03v3_nvt[id] @m.x106.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x106.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x106.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x107.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x107.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x107.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x107.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x107.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x107.msky130_fd_pr__nfet_03v3_nvt[id] @m.x107.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x107.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x107.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x108.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x108.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x108.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x108.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x108.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x108.msky130_fd_pr__nfet_03v3_nvt[id] @m.x108.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x108.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x108.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x109.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x109.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x109.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x109.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x109.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x109.msky130_fd_pr__nfet_03v3_nvt[id] @m.x109.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x109.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x109.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x110.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x110.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x110.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x110.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x110.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x110.msky130_fd_pr__nfet_03v3_nvt[id] @m.x110.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x110.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x110.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x111.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x111.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x111.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x111.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x111.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x111.msky130_fd_pr__nfet_03v3_nvt[id] @m.x111.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x111.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x111.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x112.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x112.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x112.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x112.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x112.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x112.msky130_fd_pr__nfet_03v3_nvt[id] @m.x112.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x112.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x112.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x113.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x113.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x113.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x113.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x113.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x113.msky130_fd_pr__nfet_03v3_nvt[id] @m.x113.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x113.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x113.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x114.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x114.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x114.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x114.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x114.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x114.msky130_fd_pr__nfet_03v3_nvt[id] @m.x114.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x114.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x114.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x115.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x115.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x115.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x115.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x115.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x115.msky130_fd_pr__nfet_03v3_nvt[id] @m.x115.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x115.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x115.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x116.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x116.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x116.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x116.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x116.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x116.msky130_fd_pr__nfet_03v3_nvt[id] @m.x116.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x116.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x116.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x117.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x117.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x117.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x117.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x117.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x117.msky130_fd_pr__nfet_03v3_nvt[id] @m.x117.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x117.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x117.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x118.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x118.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x118.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x118.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x118.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x118.msky130_fd_pr__nfet_03v3_nvt[id] @m.x118.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x118.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x118.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x119.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x119.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x119.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x119.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x119.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x119.msky130_fd_pr__nfet_03v3_nvt[id] @m.x119.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x119.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x119.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x120.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x120.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x120.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x120.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x120.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x120.msky130_fd_pr__nfet_03v3_nvt[id] @m.x120.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x120.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x120.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x121.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x121.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x121.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x121.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x121.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x121.msky130_fd_pr__nfet_03v3_nvt[id] @m.x121.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x121.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x121.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x122.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x122.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x122.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x122.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x122.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x122.msky130_fd_pr__nfet_03v3_nvt[id] @m.x122.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x122.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x122.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x123.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x123.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x123.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x123.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x123.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x123.msky130_fd_pr__nfet_03v3_nvt[id] @m.x123.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x123.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x123.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x124.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x124.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x124.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x124.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x124.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x124.msky130_fd_pr__nfet_03v3_nvt[id] @m.x124.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x124.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x124.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x125.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x125.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x125.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x125.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x125.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x125.msky130_fd_pr__nfet_03v3_nvt[id] @m.x125.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x125.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x125.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x126.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x126.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x126.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x126.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x126.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x126.msky130_fd_pr__nfet_03v3_nvt[id] @m.x126.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x126.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x126.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x127.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x127.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x127.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x127.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x127.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x127.msky130_fd_pr__nfet_03v3_nvt[id] @m.x127.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x127.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x127.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x128.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x128.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x128.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x128.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x128.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x128.msky130_fd_pr__nfet_03v3_nvt[id] @m.x128.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x128.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x128.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x129.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x129.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x129.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x129.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x129.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x129.msky130_fd_pr__nfet_03v3_nvt[id] @m.x129.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x129.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x129.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x130.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x130.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x130.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x130.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x130.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x130.msky130_fd_pr__nfet_03v3_nvt[id] @m.x130.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x130.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x130.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x131.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x131.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x131.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x131.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x131.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x131.msky130_fd_pr__nfet_03v3_nvt[id] @m.x131.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x131.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x131.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x132.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x132.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x132.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x132.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x132.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x132.msky130_fd_pr__nfet_03v3_nvt[id] @m.x132.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x132.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x132.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x133.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x133.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x133.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x133.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x133.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x133.msky130_fd_pr__nfet_03v3_nvt[id] @m.x133.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x133.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x133.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x134.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x134.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x134.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x134.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x134.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x134.msky130_fd_pr__nfet_03v3_nvt[id] @m.x134.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x134.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x134.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x135.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x135.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x135.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x135.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x135.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x135.msky130_fd_pr__nfet_03v3_nvt[id] @m.x135.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x135.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x135.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x136.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x136.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x136.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x136.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x136.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x136.msky130_fd_pr__nfet_03v3_nvt[id] @m.x136.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x136.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x136.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x137.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x137.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x137.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x137.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x137.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x137.msky130_fd_pr__nfet_03v3_nvt[id] @m.x137.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x137.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x137.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x138.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x138.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x138.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x138.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x138.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x138.msky130_fd_pr__nfet_03v3_nvt[id] @m.x138.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x138.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x138.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x139.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x139.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x139.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x139.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x139.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x139.msky130_fd_pr__nfet_03v3_nvt[id] @m.x139.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x139.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x139.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x140.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x140.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x140.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x140.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x140.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x140.msky130_fd_pr__nfet_03v3_nvt[id] @m.x140.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x140.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x140.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x141.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x141.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x141.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x141.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x141.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x141.msky130_fd_pr__nfet_03v3_nvt[id] @m.x141.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x141.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x141.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x142.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x142.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x142.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x142.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x142.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x142.msky130_fd_pr__nfet_03v3_nvt[id] @m.x142.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x142.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x142.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x143.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x143.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x143.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x143.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x143.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x143.msky130_fd_pr__nfet_03v3_nvt[id] @m.x143.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x143.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x143.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x144.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x144.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x144.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x144.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x144.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x144.msky130_fd_pr__nfet_03v3_nvt[id] @m.x144.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x144.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x144.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x145.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x145.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x145.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x145.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x145.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x145.msky130_fd_pr__nfet_03v3_nvt[id] @m.x145.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x145.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x145.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x146.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x146.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x146.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x146.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x146.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x146.msky130_fd_pr__nfet_03v3_nvt[id] @m.x146.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x146.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x146.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x147.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x147.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x147.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x147.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x147.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x147.msky130_fd_pr__nfet_03v3_nvt[id] @m.x147.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x147.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x147.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x148.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x148.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x148.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x148.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x148.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x148.msky130_fd_pr__nfet_03v3_nvt[id] @m.x148.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x148.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x148.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x149.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x149.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x149.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x149.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x149.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x149.msky130_fd_pr__nfet_03v3_nvt[id] @m.x149.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x149.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x149.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x150.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x150.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x150.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x150.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x150.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x150.msky130_fd_pr__nfet_03v3_nvt[id] @m.x150.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x150.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x150.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x151.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x151.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x151.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x151.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x151.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x151.msky130_fd_pr__nfet_03v3_nvt[id] @m.x151.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x151.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x151.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x152.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x152.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x152.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x152.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x152.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x152.msky130_fd_pr__nfet_03v3_nvt[id] @m.x152.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x152.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x152.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x153.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x153.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x153.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x153.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x153.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x153.msky130_fd_pr__nfet_03v3_nvt[id] @m.x153.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x153.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x153.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x154.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x154.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x154.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x154.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x154.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x154.msky130_fd_pr__nfet_03v3_nvt[id] @m.x154.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x154.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x154.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x155.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x155.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x155.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x155.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x155.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x155.msky130_fd_pr__nfet_03v3_nvt[id] @m.x155.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x155.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x155.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x156.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x156.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x156.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x156.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x156.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x156.msky130_fd_pr__nfet_03v3_nvt[id] @m.x156.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x156.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x156.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x157.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x157.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x157.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x157.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x157.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x157.msky130_fd_pr__nfet_03v3_nvt[id] @m.x157.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x157.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x157.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x158.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x158.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x158.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x158.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x158.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x158.msky130_fd_pr__nfet_03v3_nvt[id] @m.x158.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x158.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x158.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x159.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x159.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x159.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x159.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x159.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x159.msky130_fd_pr__nfet_03v3_nvt[id] @m.x159.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x159.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x159.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x160.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x160.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x160.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x160.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x160.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x160.msky130_fd_pr__nfet_03v3_nvt[id] @m.x160.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x160.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x160.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x161.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x161.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x161.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x161.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x161.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x161.msky130_fd_pr__nfet_03v3_nvt[id] @m.x161.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x161.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x161.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x162.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x162.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x162.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x162.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x162.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x162.msky130_fd_pr__nfet_03v3_nvt[id] @m.x162.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x162.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x162.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x163.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x163.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x163.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x163.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x163.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x163.msky130_fd_pr__nfet_03v3_nvt[id] @m.x163.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x163.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x163.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x164.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x164.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x164.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x164.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x164.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x164.msky130_fd_pr__nfet_03v3_nvt[id] @m.x164.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x164.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x164.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x165.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x165.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x165.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x165.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x165.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x165.msky130_fd_pr__nfet_03v3_nvt[id] @m.x165.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x165.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x165.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x166.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x166.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x166.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x166.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x166.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x166.msky130_fd_pr__nfet_03v3_nvt[id] @m.x166.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x166.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x166.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x167.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x167.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x167.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x167.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x167.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x167.msky130_fd_pr__nfet_03v3_nvt[id] @m.x167.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x167.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x167.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x168.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x168.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x168.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x168.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x168.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x168.msky130_fd_pr__nfet_03v3_nvt[id] @m.x168.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x168.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x168.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x169.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x169.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x169.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x169.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x169.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x169.msky130_fd_pr__nfet_03v3_nvt[id] @m.x169.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x169.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x169.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x170.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x170.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x170.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x170.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x170.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x170.msky130_fd_pr__nfet_03v3_nvt[id] @m.x170.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x170.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x170.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x171.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x171.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x171.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x171.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x171.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x171.msky130_fd_pr__nfet_03v3_nvt[id] @m.x171.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x171.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x171.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x172.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x172.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x172.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x172.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x172.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x172.msky130_fd_pr__nfet_03v3_nvt[id] @m.x172.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x172.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x172.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x173.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x173.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x173.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x173.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x173.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x173.msky130_fd_pr__nfet_03v3_nvt[id] @m.x173.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x173.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x173.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x174.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x174.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x174.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x174.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x174.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x174.msky130_fd_pr__nfet_03v3_nvt[id] @m.x174.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x174.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x174.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x175.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x175.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x175.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x175.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x175.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x175.msky130_fd_pr__nfet_03v3_nvt[id] @m.x175.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x175.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x175.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x176.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x176.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x176.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x176.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x176.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x176.msky130_fd_pr__nfet_03v3_nvt[id] @m.x176.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x176.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x176.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x177.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x177.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x177.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x177.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x177.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x177.msky130_fd_pr__nfet_03v3_nvt[id] @m.x177.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x177.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x177.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x178.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x178.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x178.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x178.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x178.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x178.msky130_fd_pr__nfet_03v3_nvt[id] @m.x178.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x178.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x178.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x179.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x179.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x179.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x179.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x179.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x179.msky130_fd_pr__nfet_03v3_nvt[id] @m.x179.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x179.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x179.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x180.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x180.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x180.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x180.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x180.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x180.msky130_fd_pr__nfet_03v3_nvt[id] @m.x180.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x180.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x180.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x181.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x181.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x181.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x181.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x181.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x181.msky130_fd_pr__nfet_03v3_nvt[id] @m.x181.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x181.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x181.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x182.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x182.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x182.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x182.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x182.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x182.msky130_fd_pr__nfet_03v3_nvt[id] @m.x182.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x182.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x182.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x183.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x183.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x183.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x183.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x183.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x183.msky130_fd_pr__nfet_03v3_nvt[id] @m.x183.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x183.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x183.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x184.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x184.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x184.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x184.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x184.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x184.msky130_fd_pr__nfet_03v3_nvt[id] @m.x184.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x184.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x184.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x185.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x185.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x185.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x185.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x185.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x185.msky130_fd_pr__nfet_03v3_nvt[id] @m.x185.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x185.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x185.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x186.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x186.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x186.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x186.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x186.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x186.msky130_fd_pr__nfet_03v3_nvt[id] @m.x186.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x186.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x186.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x187.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x187.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x187.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x187.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x187.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x187.msky130_fd_pr__nfet_03v3_nvt[id] @m.x187.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x187.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x187.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x188.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x188.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x188.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x188.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x188.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x188.msky130_fd_pr__nfet_03v3_nvt[id] @m.x188.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x188.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x188.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x189.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x189.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x189.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x189.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x189.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x189.msky130_fd_pr__nfet_03v3_nvt[id] @m.x189.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x189.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x189.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x190.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x190.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x190.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x190.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x190.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x190.msky130_fd_pr__nfet_03v3_nvt[id] @m.x190.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x190.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x190.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x191.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x191.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x191.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x191.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x191.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x191.msky130_fd_pr__nfet_03v3_nvt[id] @m.x191.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x191.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x191.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x192.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x192.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x192.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x192.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x192.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x192.msky130_fd_pr__nfet_03v3_nvt[id] @m.x192.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x192.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x192.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x193.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x193.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x193.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x193.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x193.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x193.msky130_fd_pr__nfet_03v3_nvt[id] @m.x193.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x193.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x193.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x194.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x194.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x194.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x194.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x194.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x194.msky130_fd_pr__nfet_03v3_nvt[id] @m.x194.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x194.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x194.msky130_fd_pr__nfet_03v3_nvt[gmbs] @m.x195.msky130_fd_pr__nfet_03v3_nvt[vth] @m.x195.msky130_fd_pr__nfet_03v3_nvt[vgsteff] @m.x195.msky130_fd_pr__nfet_03v3_nvt[vdsat] @m.x195.msky130_fd_pr__nfet_03v3_nvt[vdseff] @m.x195.msky130_fd_pr__nfet_03v3_nvt[isub] @m.x195.msky130_fd_pr__nfet_03v3_nvt[id] @m.x195.msky130_fd_pr__nfet_03v3_nvt[gm] @m.x195.msky130_fd_pr__nfet_03v3_nvt[gds] @m.x195.msky130_fd_pr__nfet_03v3_nvt[gmbs]
* reltol: 1e-3
x1 d1 g1 0 b1 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd1 d1 0 0
vg1 g1 0 0
vb1 b1 0 0
x2 d2 g2 0 b2 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd2 d2 0 0
vg2 g2 0 0.275
vb2 b2 0 0
x3 d3 g3 0 b3 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd3 d3 0 0
vg3 g3 0 0.55
vb3 b3 0 0
x4 d4 g4 0 b4 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd4 d4 0 0
vg4 g4 0 0.825
vb4 b4 0 0
x5 d5 g5 0 b5 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd5 d5 0 0
vg5 g5 0 1.1
vb5 b5 0 0
x6 d6 g6 0 b6 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd6 d6 0 0
vg6 g6 0 1.375
vb6 b6 0 0
x7 d7 g7 0 b7 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd7 d7 0 0
vg7 g7 0 1.65
vb7 b7 0 0
x8 d8 g8 0 b8 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd8 d8 0 0
vg8 g8 0 1.925
vb8 b8 0 0
x9 d9 g9 0 b9 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd9 d9 0 0
vg9 g9 0 2.2
vb9 b9 0 0
x10 d10 g10 0 b10 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd10 d10 0 0
vg10 g10 0 2.475
vb10 b10 0 0
x11 d11 g11 0 b11 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd11 d11 0 0
vg11 g11 0 2.75
vb11 b11 0 0
x12 d12 g12 0 b12 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd12 d12 0 0
vg12 g12 0 3.025
vb12 b12 0 0
x13 d13 g13 0 b13 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd13 d13 0 0
vg13 g13 0 3.3
vb13 b13 0 0
x14 d14 g14 0 b14 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd14 d14 0 0.825
vg14 g14 0 0
vb14 b14 0 0
x15 d15 g15 0 b15 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd15 d15 0 0.825
vg15 g15 0 0.275
vb15 b15 0 0
x16 d16 g16 0 b16 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd16 d16 0 0.825
vg16 g16 0 0.55
vb16 b16 0 0
x17 d17 g17 0 b17 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd17 d17 0 0.825
vg17 g17 0 0.825
vb17 b17 0 0
x18 d18 g18 0 b18 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd18 d18 0 0.825
vg18 g18 0 1.1
vb18 b18 0 0
x19 d19 g19 0 b19 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd19 d19 0 0.825
vg19 g19 0 1.375
vb19 b19 0 0
x20 d20 g20 0 b20 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd20 d20 0 0.825
vg20 g20 0 1.65
vb20 b20 0 0
x21 d21 g21 0 b21 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd21 d21 0 0.825
vg21 g21 0 1.925
vb21 b21 0 0
x22 d22 g22 0 b22 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd22 d22 0 0.825
vg22 g22 0 2.2
vb22 b22 0 0
x23 d23 g23 0 b23 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd23 d23 0 0.825
vg23 g23 0 2.475
vb23 b23 0 0
x24 d24 g24 0 b24 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd24 d24 0 0.825
vg24 g24 0 2.75
vb24 b24 0 0
x25 d25 g25 0 b25 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd25 d25 0 0.825
vg25 g25 0 3.025
vb25 b25 0 0
x26 d26 g26 0 b26 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd26 d26 0 0.825
vg26 g26 0 3.3
vb26 b26 0 0
x27 d27 g27 0 b27 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd27 d27 0 1.65
vg27 g27 0 0
vb27 b27 0 0
x28 d28 g28 0 b28 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd28 d28 0 1.65
vg28 g28 0 0.275
vb28 b28 0 0
x29 d29 g29 0 b29 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd29 d29 0 1.65
vg29 g29 0 0.55
vb29 b29 0 0
x30 d30 g30 0 b30 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd30 d30 0 1.65
vg30 g30 0 0.825
vb30 b30 0 0
x31 d31 g31 0 b31 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd31 d31 0 1.65
vg31 g31 0 1.1
vb31 b31 0 0
x32 d32 g32 0 b32 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd32 d32 0 1.65
vg32 g32 0 1.375
vb32 b32 0 0
x33 d33 g33 0 b33 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd33 d33 0 1.65
vg33 g33 0 1.65
vb33 b33 0 0
x34 d34 g34 0 b34 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd34 d34 0 1.65
vg34 g34 0 1.925
vb34 b34 0 0
x35 d35 g35 0 b35 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd35 d35 0 1.65
vg35 g35 0 2.2
vb35 b35 0 0
x36 d36 g36 0 b36 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd36 d36 0 1.65
vg36 g36 0 2.475
vb36 b36 0 0
x37 d37 g37 0 b37 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd37 d37 0 1.65
vg37 g37 0 2.75
vb37 b37 0 0
x38 d38 g38 0 b38 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd38 d38 0 1.65
vg38 g38 0 3.025
vb38 b38 0 0
x39 d39 g39 0 b39 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd39 d39 0 1.65
vg39 g39 0 3.3
vb39 b39 0 0
x40 d40 g40 0 b40 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd40 d40 0 2.475
vg40 g40 0 0
vb40 b40 0 0
x41 d41 g41 0 b41 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd41 d41 0 2.475
vg41 g41 0 0.275
vb41 b41 0 0
x42 d42 g42 0 b42 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd42 d42 0 2.475
vg42 g42 0 0.55
vb42 b42 0 0
x43 d43 g43 0 b43 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd43 d43 0 2.475
vg43 g43 0 0.825
vb43 b43 0 0
x44 d44 g44 0 b44 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd44 d44 0 2.475
vg44 g44 0 1.1
vb44 b44 0 0
x45 d45 g45 0 b45 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd45 d45 0 2.475
vg45 g45 0 1.375
vb45 b45 0 0
x46 d46 g46 0 b46 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd46 d46 0 2.475
vg46 g46 0 1.65
vb46 b46 0 0
x47 d47 g47 0 b47 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd47 d47 0 2.475
vg47 g47 0 1.925
vb47 b47 0 0
x48 d48 g48 0 b48 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd48 d48 0 2.475
vg48 g48 0 2.2
vb48 b48 0 0
x49 d49 g49 0 b49 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd49 d49 0 2.475
vg49 g49 0 2.475
vb49 b49 0 0
x50 d50 g50 0 b50 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd50 d50 0 2.475
vg50 g50 0 2.75
vb50 b50 0 0
x51 d51 g51 0 b51 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd51 d51 0 2.475
vg51 g51 0 3.025
vb51 b51 0 0
x52 d52 g52 0 b52 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd52 d52 0 2.475
vg52 g52 0 3.3
vb52 b52 0 0
x53 d53 g53 0 b53 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd53 d53 0 3.3
vg53 g53 0 0
vb53 b53 0 0
x54 d54 g54 0 b54 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd54 d54 0 3.3
vg54 g54 0 0.275
vb54 b54 0 0
x55 d55 g55 0 b55 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd55 d55 0 3.3
vg55 g55 0 0.55
vb55 b55 0 0
x56 d56 g56 0 b56 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd56 d56 0 3.3
vg56 g56 0 0.825
vb56 b56 0 0
x57 d57 g57 0 b57 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd57 d57 0 3.3
vg57 g57 0 1.1
vb57 b57 0 0
x58 d58 g58 0 b58 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd58 d58 0 3.3
vg58 g58 0 1.375
vb58 b58 0 0
x59 d59 g59 0 b59 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd59 d59 0 3.3
vg59 g59 0 1.65
vb59 b59 0 0
x60 d60 g60 0 b60 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd60 d60 0 3.3
vg60 g60 0 1.925
vb60 b60 0 0
x61 d61 g61 0 b61 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd61 d61 0 3.3
vg61 g61 0 2.2
vb61 b61 0 0
x62 d62 g62 0 b62 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd62 d62 0 3.3
vg62 g62 0 2.475
vb62 b62 0 0
x63 d63 g63 0 b63 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd63 d63 0 3.3
vg63 g63 0 2.75
vb63 b63 0 0
x64 d64 g64 0 b64 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd64 d64 0 3.3
vg64 g64 0 3.025
vb64 b64 0 0
x65 d65 g65 0 b65 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd65 d65 0 3.3
vg65 g65 0 3.3
vb65 b65 0 0
x66 d66 g66 0 b66 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd66 d66 0 0
vg66 g66 0 0
vb66 b66 0 -1.65
x67 d67 g67 0 b67 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd67 d67 0 0
vg67 g67 0 0.275
vb67 b67 0 -1.65
x68 d68 g68 0 b68 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd68 d68 0 0
vg68 g68 0 0.55
vb68 b68 0 -1.65
x69 d69 g69 0 b69 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd69 d69 0 0
vg69 g69 0 0.825
vb69 b69 0 -1.65
x70 d70 g70 0 b70 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd70 d70 0 0
vg70 g70 0 1.1
vb70 b70 0 -1.65
x71 d71 g71 0 b71 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd71 d71 0 0
vg71 g71 0 1.375
vb71 b71 0 -1.65
x72 d72 g72 0 b72 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd72 d72 0 0
vg72 g72 0 1.65
vb72 b72 0 -1.65
x73 d73 g73 0 b73 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd73 d73 0 0
vg73 g73 0 1.925
vb73 b73 0 -1.65
x74 d74 g74 0 b74 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd74 d74 0 0
vg74 g74 0 2.2
vb74 b74 0 -1.65
x75 d75 g75 0 b75 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd75 d75 0 0
vg75 g75 0 2.475
vb75 b75 0 -1.65
x76 d76 g76 0 b76 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd76 d76 0 0
vg76 g76 0 2.75
vb76 b76 0 -1.65
x77 d77 g77 0 b77 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd77 d77 0 0
vg77 g77 0 3.025
vb77 b77 0 -1.65
x78 d78 g78 0 b78 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd78 d78 0 0
vg78 g78 0 3.3
vb78 b78 0 -1.65
x79 d79 g79 0 b79 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd79 d79 0 0.825
vg79 g79 0 0
vb79 b79 0 -1.65
x80 d80 g80 0 b80 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd80 d80 0 0.825
vg80 g80 0 0.275
vb80 b80 0 -1.65
x81 d81 g81 0 b81 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd81 d81 0 0.825
vg81 g81 0 0.55
vb81 b81 0 -1.65
x82 d82 g82 0 b82 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd82 d82 0 0.825
vg82 g82 0 0.825
vb82 b82 0 -1.65
x83 d83 g83 0 b83 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd83 d83 0 0.825
vg83 g83 0 1.1
vb83 b83 0 -1.65
x84 d84 g84 0 b84 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd84 d84 0 0.825
vg84 g84 0 1.375
vb84 b84 0 -1.65
x85 d85 g85 0 b85 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd85 d85 0 0.825
vg85 g85 0 1.65
vb85 b85 0 -1.65
x86 d86 g86 0 b86 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd86 d86 0 0.825
vg86 g86 0 1.925
vb86 b86 0 -1.65
x87 d87 g87 0 b87 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd87 d87 0 0.825
vg87 g87 0 2.2
vb87 b87 0 -1.65
x88 d88 g88 0 b88 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd88 d88 0 0.825
vg88 g88 0 2.475
vb88 b88 0 -1.65
x89 d89 g89 0 b89 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd89 d89 0 0.825
vg89 g89 0 2.75
vb89 b89 0 -1.65
x90 d90 g90 0 b90 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd90 d90 0 0.825
vg90 g90 0 3.025
vb90 b90 0 -1.65
x91 d91 g91 0 b91 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd91 d91 0 0.825
vg91 g91 0 3.3
vb91 b91 0 -1.65
x92 d92 g92 0 b92 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd92 d92 0 1.65
vg92 g92 0 0
vb92 b92 0 -1.65
x93 d93 g93 0 b93 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd93 d93 0 1.65
vg93 g93 0 0.275
vb93 b93 0 -1.65
x94 d94 g94 0 b94 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd94 d94 0 1.65
vg94 g94 0 0.55
vb94 b94 0 -1.65
x95 d95 g95 0 b95 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd95 d95 0 1.65
vg95 g95 0 0.825
vb95 b95 0 -1.65
x96 d96 g96 0 b96 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd96 d96 0 1.65
vg96 g96 0 1.1
vb96 b96 0 -1.65
x97 d97 g97 0 b97 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd97 d97 0 1.65
vg97 g97 0 1.375
vb97 b97 0 -1.65
x98 d98 g98 0 b98 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd98 d98 0 1.65
vg98 g98 0 1.65
vb98 b98 0 -1.65
x99 d99 g99 0 b99 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd99 d99 0 1.65
vg99 g99 0 1.925
vb99 b99 0 -1.65
x100 d100 g100 0 b100 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd100 d100 0 1.65
vg100 g100 0 2.2
vb100 b100 0 -1.65
x101 d101 g101 0 b101 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd101 d101 0 1.65
vg101 g101 0 2.475
vb101 b101 0 -1.65
x102 d102 g102 0 b102 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd102 d102 0 1.65
vg102 g102 0 2.75
vb102 b102 0 -1.65
x103 d103 g103 0 b103 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd103 d103 0 1.65
vg103 g103 0 3.025
vb103 b103 0 -1.65
x104 d104 g104 0 b104 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd104 d104 0 1.65
vg104 g104 0 3.3
vb104 b104 0 -1.65
x105 d105 g105 0 b105 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd105 d105 0 2.475
vg105 g105 0 0
vb105 b105 0 -1.65
x106 d106 g106 0 b106 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd106 d106 0 2.475
vg106 g106 0 0.275
vb106 b106 0 -1.65
x107 d107 g107 0 b107 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd107 d107 0 2.475
vg107 g107 0 0.55
vb107 b107 0 -1.65
x108 d108 g108 0 b108 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd108 d108 0 2.475
vg108 g108 0 0.825
vb108 b108 0 -1.65
x109 d109 g109 0 b109 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd109 d109 0 2.475
vg109 g109 0 1.1
vb109 b109 0 -1.65
x110 d110 g110 0 b110 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd110 d110 0 2.475
vg110 g110 0 1.375
vb110 b110 0 -1.65
x111 d111 g111 0 b111 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd111 d111 0 2.475
vg111 g111 0 1.65
vb111 b111 0 -1.65
x112 d112 g112 0 b112 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd112 d112 0 2.475
vg112 g112 0 1.925
vb112 b112 0 -1.65
x113 d113 g113 0 b113 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd113 d113 0 2.475
vg113 g113 0 2.2
vb113 b113 0 -1.65
x114 d114 g114 0 b114 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd114 d114 0 2.475
vg114 g114 0 2.475
vb114 b114 0 -1.65
x115 d115 g115 0 b115 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd115 d115 0 2.475
vg115 g115 0 2.75
vb115 b115 0 -1.65
x116 d116 g116 0 b116 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd116 d116 0 2.475
vg116 g116 0 3.025
vb116 b116 0 -1.65
x117 d117 g117 0 b117 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd117 d117 0 2.475
vg117 g117 0 3.3
vb117 b117 0 -1.65
x118 d118 g118 0 b118 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd118 d118 0 3.3
vg118 g118 0 0
vb118 b118 0 -1.65
x119 d119 g119 0 b119 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd119 d119 0 3.3
vg119 g119 0 0.275
vb119 b119 0 -1.65
x120 d120 g120 0 b120 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd120 d120 0 3.3
vg120 g120 0 0.55
vb120 b120 0 -1.65
x121 d121 g121 0 b121 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd121 d121 0 3.3
vg121 g121 0 0.825
vb121 b121 0 -1.65
x122 d122 g122 0 b122 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd122 d122 0 3.3
vg122 g122 0 1.1
vb122 b122 0 -1.65
x123 d123 g123 0 b123 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd123 d123 0 3.3
vg123 g123 0 1.375
vb123 b123 0 -1.65
x124 d124 g124 0 b124 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd124 d124 0 3.3
vg124 g124 0 1.65
vb124 b124 0 -1.65
x125 d125 g125 0 b125 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd125 d125 0 3.3
vg125 g125 0 1.925
vb125 b125 0 -1.65
x126 d126 g126 0 b126 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd126 d126 0 3.3
vg126 g126 0 2.2
vb126 b126 0 -1.65
x127 d127 g127 0 b127 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd127 d127 0 3.3
vg127 g127 0 2.475
vb127 b127 0 -1.65
x128 d128 g128 0 b128 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd128 d128 0 3.3
vg128 g128 0 2.75
vb128 b128 0 -1.65
x129 d129 g129 0 b129 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd129 d129 0 3.3
vg129 g129 0 3.025
vb129 b129 0 -1.65
x130 d130 g130 0 b130 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd130 d130 0 3.3
vg130 g130 0 3.3
vb130 b130 0 -1.65
x131 d131 g131 0 b131 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd131 d131 0 0
vg131 g131 0 0
vb131 b131 0 -3.3
x132 d132 g132 0 b132 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd132 d132 0 0
vg132 g132 0 0.275
vb132 b132 0 -3.3
x133 d133 g133 0 b133 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd133 d133 0 0
vg133 g133 0 0.55
vb133 b133 0 -3.3
x134 d134 g134 0 b134 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd134 d134 0 0
vg134 g134 0 0.825
vb134 b134 0 -3.3
x135 d135 g135 0 b135 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd135 d135 0 0
vg135 g135 0 1.1
vb135 b135 0 -3.3
x136 d136 g136 0 b136 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd136 d136 0 0
vg136 g136 0 1.375
vb136 b136 0 -3.3
x137 d137 g137 0 b137 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd137 d137 0 0
vg137 g137 0 1.65
vb137 b137 0 -3.3
x138 d138 g138 0 b138 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd138 d138 0 0
vg138 g138 0 1.925
vb138 b138 0 -3.3
x139 d139 g139 0 b139 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd139 d139 0 0
vg139 g139 0 2.2
vb139 b139 0 -3.3
x140 d140 g140 0 b140 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd140 d140 0 0
vg140 g140 0 2.475
vb140 b140 0 -3.3
x141 d141 g141 0 b141 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd141 d141 0 0
vg141 g141 0 2.75
vb141 b141 0 -3.3
x142 d142 g142 0 b142 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd142 d142 0 0
vg142 g142 0 3.025
vb142 b142 0 -3.3
x143 d143 g143 0 b143 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd143 d143 0 0
vg143 g143 0 3.3
vb143 b143 0 -3.3
x144 d144 g144 0 b144 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd144 d144 0 0.825
vg144 g144 0 0
vb144 b144 0 -3.3
x145 d145 g145 0 b145 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd145 d145 0 0.825
vg145 g145 0 0.275
vb145 b145 0 -3.3
x146 d146 g146 0 b146 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd146 d146 0 0.825
vg146 g146 0 0.55
vb146 b146 0 -3.3
x147 d147 g147 0 b147 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd147 d147 0 0.825
vg147 g147 0 0.825
vb147 b147 0 -3.3
x148 d148 g148 0 b148 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd148 d148 0 0.825
vg148 g148 0 1.1
vb148 b148 0 -3.3
x149 d149 g149 0 b149 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd149 d149 0 0.825
vg149 g149 0 1.375
vb149 b149 0 -3.3
x150 d150 g150 0 b150 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd150 d150 0 0.825
vg150 g150 0 1.65
vb150 b150 0 -3.3
x151 d151 g151 0 b151 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd151 d151 0 0.825
vg151 g151 0 1.925
vb151 b151 0 -3.3
x152 d152 g152 0 b152 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd152 d152 0 0.825
vg152 g152 0 2.2
vb152 b152 0 -3.3
x153 d153 g153 0 b153 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd153 d153 0 0.825
vg153 g153 0 2.475
vb153 b153 0 -3.3
x154 d154 g154 0 b154 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd154 d154 0 0.825
vg154 g154 0 2.75
vb154 b154 0 -3.3
x155 d155 g155 0 b155 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd155 d155 0 0.825
vg155 g155 0 3.025
vb155 b155 0 -3.3
x156 d156 g156 0 b156 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd156 d156 0 0.825
vg156 g156 0 3.3
vb156 b156 0 -3.3
x157 d157 g157 0 b157 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd157 d157 0 1.65
vg157 g157 0 0
vb157 b157 0 -3.3
x158 d158 g158 0 b158 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd158 d158 0 1.65
vg158 g158 0 0.275
vb158 b158 0 -3.3
x159 d159 g159 0 b159 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd159 d159 0 1.65
vg159 g159 0 0.55
vb159 b159 0 -3.3
x160 d160 g160 0 b160 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd160 d160 0 1.65
vg160 g160 0 0.825
vb160 b160 0 -3.3
x161 d161 g161 0 b161 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd161 d161 0 1.65
vg161 g161 0 1.1
vb161 b161 0 -3.3
x162 d162 g162 0 b162 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd162 d162 0 1.65
vg162 g162 0 1.375
vb162 b162 0 -3.3
x163 d163 g163 0 b163 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd163 d163 0 1.65
vg163 g163 0 1.65
vb163 b163 0 -3.3
x164 d164 g164 0 b164 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd164 d164 0 1.65
vg164 g164 0 1.925
vb164 b164 0 -3.3
x165 d165 g165 0 b165 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd165 d165 0 1.65
vg165 g165 0 2.2
vb165 b165 0 -3.3
x166 d166 g166 0 b166 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd166 d166 0 1.65
vg166 g166 0 2.475
vb166 b166 0 -3.3
x167 d167 g167 0 b167 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd167 d167 0 1.65
vg167 g167 0 2.75
vb167 b167 0 -3.3
x168 d168 g168 0 b168 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd168 d168 0 1.65
vg168 g168 0 3.025
vb168 b168 0 -3.3
x169 d169 g169 0 b169 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd169 d169 0 1.65
vg169 g169 0 3.3
vb169 b169 0 -3.3
x170 d170 g170 0 b170 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd170 d170 0 2.475
vg170 g170 0 0
vb170 b170 0 -3.3
x171 d171 g171 0 b171 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd171 d171 0 2.475
vg171 g171 0 0.275
vb171 b171 0 -3.3
x172 d172 g172 0 b172 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd172 d172 0 2.475
vg172 g172 0 0.55
vb172 b172 0 -3.3
x173 d173 g173 0 b173 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd173 d173 0 2.475
vg173 g173 0 0.825
vb173 b173 0 -3.3
x174 d174 g174 0 b174 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd174 d174 0 2.475
vg174 g174 0 1.1
vb174 b174 0 -3.3
x175 d175 g175 0 b175 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd175 d175 0 2.475
vg175 g175 0 1.375
vb175 b175 0 -3.3
x176 d176 g176 0 b176 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd176 d176 0 2.475
vg176 g176 0 1.65
vb176 b176 0 -3.3
x177 d177 g177 0 b177 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd177 d177 0 2.475
vg177 g177 0 1.925
vb177 b177 0 -3.3
x178 d178 g178 0 b178 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd178 d178 0 2.475
vg178 g178 0 2.2
vb178 b178 0 -3.3
x179 d179 g179 0 b179 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd179 d179 0 2.475
vg179 g179 0 2.475
vb179 b179 0 -3.3
x180 d180 g180 0 b180 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd180 d180 0 2.475
vg180 g180 0 2.75
vb180 b180 0 -3.3
x181 d181 g181 0 b181 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd181 d181 0 2.475
vg181 g181 0 3.025
vb181 b181 0 -3.3
x182 d182 g182 0 b182 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd182 d182 0 2.475
vg182 g182 0 3.3
vb182 b182 0 -3.3
x183 d183 g183 0 b183 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd183 d183 0 3.3
vg183 g183 0 0
vb183 b183 0 -3.3
x184 d184 g184 0 b184 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd184 d184 0 3.3
vg184 g184 0 0.275
vb184 b184 0 -3.3
x185 d185 g185 0 b185 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd185 d185 0 3.3
vg185 g185 0 0.55
vb185 b185 0 -3.3
x186 d186 g186 0 b186 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd186 d186 0 3.3
vg186 g186 0 0.825
vb186 b186 0 -3.3
x187 d187 g187 0 b187 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd187 d187 0 3.3
vg187 g187 0 1.1
vb187 b187 0 -3.3
x188 d188 g188 0 b188 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd188 d188 0 3.3
vg188 g188 0 1.375
vb188 b188 0 -3.3
x189 d189 g189 0 b189 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd189 d189 0 3.3
vg189 g189 0 1.65
vb189 b189 0 -3.3
x190 d190 g190 0 b190 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd190 d190 0 3.3
vg190 g190 0 1.925
vb190 b190 0 -3.3
x191 d191 g191 0 b191 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd191 d191 0 3.3
vg191 g191 0 2.2
vb191 b191 0 -3.3
x192 d192 g192 0 b192 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd192 d192 0 3.3
vg192 g192 0 2.475
vb192 b192 0 -3.3
x193 d193 g193 0 b193 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd193 d193 0 3.3
vg193 g193 0 2.75
vb193 b193 0 -3.3
x194 d194 g194 0 b194 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd194 d194 0 3.3
vg194 g194 0 3.025
vb194 b194 0 -3.3
x195 d195 g195 0 b195 sky130_fd_pr__nfet_03v3_nvt w=1 l=0.5
vd195 d195 0 3.3
vg195 g195 0 3.3
vb195 b195 0 -3.3
