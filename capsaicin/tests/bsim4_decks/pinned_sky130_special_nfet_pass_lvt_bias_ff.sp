* The pinned sky130 `special_nfet_pass_lvt` wrapper at another corner of the library: the bias grid of
* `pinned_sky130_special_nfet_pass_lvt_bias.sp`.
* The grid takes the drain at 0.3 V, 0.6 V, 0.9 V, 1.2 V and 1.5 V, between the
* linear and the saturated point of the main deck, where `Vdseff` leaves `Vds`
* for `Vdsat`; the gate at 0.6 V, 1.2 V, 1.5 V and 1.8 V; and the body at 0 V
* and at a reverse bias of 0.9 V; 40 instances.
* The model-card reader (`capsaicin-modelcard`) selects the corner section and the bin
* and evaluates the bin's expressions and geometry terms.
* Channel current and conductances use the docs/models.md tolerance and floors; the deck
* needs `CAPSAICIN_PDK_SKY130` and is skipped without it.
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" ff
.temp 27
* observe: @m.x1.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x1.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x1.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x1.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x1.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x1.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x1.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x1.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x1.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x2.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x2.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x2.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x2.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x2.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x2.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x2.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x2.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x2.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x3.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x3.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x3.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x3.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x3.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x3.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x3.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x3.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x3.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x4.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x4.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x4.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x4.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x4.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x4.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x4.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x4.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x4.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x5.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x5.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x5.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x5.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x5.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x5.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x5.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x5.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x5.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x6.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x6.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x6.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x6.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x6.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x6.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x6.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x6.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x6.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x7.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x7.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x7.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x7.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x7.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x7.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x7.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x7.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x7.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x8.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x8.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x8.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x8.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x8.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x8.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x8.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x8.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x8.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x9.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x9.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x9.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x9.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x9.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x9.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x9.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x9.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x9.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x10.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x10.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x10.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x10.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x10.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x10.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x10.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x10.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x10.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x11.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x11.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x11.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x11.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x11.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x11.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x11.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x11.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x11.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x12.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x12.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x12.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x12.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x12.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x12.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x12.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x12.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x12.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x13.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x13.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x13.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x13.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x13.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x13.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x13.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x13.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x13.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x14.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x14.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x14.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x14.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x14.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x14.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x14.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x14.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x14.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x15.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x15.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x15.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x15.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x15.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x15.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x15.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x15.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x15.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x16.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x16.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x16.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x16.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x16.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x16.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x16.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x16.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x16.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x17.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x17.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x17.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x17.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x17.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x17.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x17.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x17.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x17.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x18.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x18.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x18.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x18.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x18.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x18.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x18.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x18.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x18.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x19.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x19.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x19.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x19.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x19.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x19.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x19.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x19.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x19.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x20.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x20.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x20.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x20.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x20.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x20.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x20.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x20.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x20.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x21.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x21.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x21.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x21.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x21.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x21.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x21.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x21.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x21.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x22.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x22.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x22.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x22.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x22.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x22.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x22.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x22.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x22.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x23.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x23.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x23.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x23.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x23.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x23.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x23.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x23.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x23.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x24.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x24.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x24.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x24.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x24.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x24.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x24.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x24.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x24.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x25.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x25.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x25.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x25.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x25.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x25.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x25.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x25.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x25.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x26.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x26.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x26.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x26.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x26.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x26.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x26.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x26.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x26.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x27.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x27.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x27.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x27.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x27.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x27.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x27.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x27.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x27.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x28.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x28.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x28.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x28.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x28.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x28.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x28.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x28.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x28.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x29.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x29.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x29.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x29.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x29.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x29.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x29.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x29.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x29.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x30.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x30.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x30.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x30.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x30.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x30.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x30.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x30.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x30.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x31.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x31.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x31.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x31.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x31.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x31.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x31.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x31.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x31.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x32.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x32.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x32.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x32.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x32.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x32.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x32.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x32.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x32.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x33.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x33.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x33.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x33.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x33.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x33.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x33.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x33.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x33.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x34.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x34.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x34.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x34.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x34.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x34.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x34.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x34.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x34.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x35.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x35.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x35.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x35.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x35.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x35.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x35.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x35.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x35.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x36.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x36.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x36.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x36.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x36.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x36.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x36.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x36.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x36.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x37.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x37.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x37.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x37.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x37.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x37.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x37.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x37.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x37.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x38.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x38.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x38.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x38.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x38.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x38.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x38.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x38.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x38.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x39.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x39.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x39.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x39.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x39.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x39.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x39.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x39.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x39.msky130_fd_pr__special_nfet_pass_lvt[gmbs] @m.x40.msky130_fd_pr__special_nfet_pass_lvt[vth] @m.x40.msky130_fd_pr__special_nfet_pass_lvt[vgsteff] @m.x40.msky130_fd_pr__special_nfet_pass_lvt[vdsat] @m.x40.msky130_fd_pr__special_nfet_pass_lvt[vdseff] @m.x40.msky130_fd_pr__special_nfet_pass_lvt[isub] @m.x40.msky130_fd_pr__special_nfet_pass_lvt[id] @m.x40.msky130_fd_pr__special_nfet_pass_lvt[gm] @m.x40.msky130_fd_pr__special_nfet_pass_lvt[gds] @m.x40.msky130_fd_pr__special_nfet_pass_lvt[gmbs]
* reltol: 1e-3
x1 d1 g1 0 b1 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd1 d1 0 0.3
vg1 g1 0 0.6
vb1 b1 0 0
x2 d2 g2 0 b2 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd2 d2 0 0.6
vg2 g2 0 0.6
vb2 b2 0 0
x3 d3 g3 0 b3 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd3 d3 0 0.9
vg3 g3 0 0.6
vb3 b3 0 0
x4 d4 g4 0 b4 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd4 d4 0 1.2
vg4 g4 0 0.6
vb4 b4 0 0
x5 d5 g5 0 b5 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd5 d5 0 1.5
vg5 g5 0 0.6
vb5 b5 0 0
x6 d6 g6 0 b6 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd6 d6 0 0.3
vg6 g6 0 1.2
vb6 b6 0 0
x7 d7 g7 0 b7 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd7 d7 0 0.6
vg7 g7 0 1.2
vb7 b7 0 0
x8 d8 g8 0 b8 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd8 d8 0 0.9
vg8 g8 0 1.2
vb8 b8 0 0
x9 d9 g9 0 b9 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd9 d9 0 1.2
vg9 g9 0 1.2
vb9 b9 0 0
x10 d10 g10 0 b10 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd10 d10 0 1.5
vg10 g10 0 1.2
vb10 b10 0 0
x11 d11 g11 0 b11 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd11 d11 0 0.3
vg11 g11 0 1.5
vb11 b11 0 0
x12 d12 g12 0 b12 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd12 d12 0 0.6
vg12 g12 0 1.5
vb12 b12 0 0
x13 d13 g13 0 b13 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd13 d13 0 0.9
vg13 g13 0 1.5
vb13 b13 0 0
x14 d14 g14 0 b14 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd14 d14 0 1.2
vg14 g14 0 1.5
vb14 b14 0 0
x15 d15 g15 0 b15 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd15 d15 0 1.5
vg15 g15 0 1.5
vb15 b15 0 0
x16 d16 g16 0 b16 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd16 d16 0 0.3
vg16 g16 0 1.8
vb16 b16 0 0
x17 d17 g17 0 b17 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd17 d17 0 0.6
vg17 g17 0 1.8
vb17 b17 0 0
x18 d18 g18 0 b18 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd18 d18 0 0.9
vg18 g18 0 1.8
vb18 b18 0 0
x19 d19 g19 0 b19 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd19 d19 0 1.2
vg19 g19 0 1.8
vb19 b19 0 0
x20 d20 g20 0 b20 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd20 d20 0 1.5
vg20 g20 0 1.8
vb20 b20 0 0
x21 d21 g21 0 b21 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd21 d21 0 0.3
vg21 g21 0 0.6
vb21 b21 0 -0.9
x22 d22 g22 0 b22 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd22 d22 0 0.6
vg22 g22 0 0.6
vb22 b22 0 -0.9
x23 d23 g23 0 b23 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd23 d23 0 0.9
vg23 g23 0 0.6
vb23 b23 0 -0.9
x24 d24 g24 0 b24 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd24 d24 0 1.2
vg24 g24 0 0.6
vb24 b24 0 -0.9
x25 d25 g25 0 b25 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd25 d25 0 1.5
vg25 g25 0 0.6
vb25 b25 0 -0.9
x26 d26 g26 0 b26 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd26 d26 0 0.3
vg26 g26 0 1.2
vb26 b26 0 -0.9
x27 d27 g27 0 b27 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd27 d27 0 0.6
vg27 g27 0 1.2
vb27 b27 0 -0.9
x28 d28 g28 0 b28 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd28 d28 0 0.9
vg28 g28 0 1.2
vb28 b28 0 -0.9
x29 d29 g29 0 b29 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd29 d29 0 1.2
vg29 g29 0 1.2
vb29 b29 0 -0.9
x30 d30 g30 0 b30 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd30 d30 0 1.5
vg30 g30 0 1.2
vb30 b30 0 -0.9
x31 d31 g31 0 b31 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd31 d31 0 0.3
vg31 g31 0 1.5
vb31 b31 0 -0.9
x32 d32 g32 0 b32 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd32 d32 0 0.6
vg32 g32 0 1.5
vb32 b32 0 -0.9
x33 d33 g33 0 b33 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd33 d33 0 0.9
vg33 g33 0 1.5
vb33 b33 0 -0.9
x34 d34 g34 0 b34 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd34 d34 0 1.2
vg34 g34 0 1.5
vb34 b34 0 -0.9
x35 d35 g35 0 b35 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd35 d35 0 1.5
vg35 g35 0 1.5
vb35 b35 0 -0.9
x36 d36 g36 0 b36 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd36 d36 0 0.3
vg36 g36 0 1.8
vb36 b36 0 -0.9
x37 d37 g37 0 b37 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd37 d37 0 0.6
vg37 g37 0 1.8
vb37 b37 0 -0.9
x38 d38 g38 0 b38 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd38 d38 0 0.9
vg38 g38 0 1.8
vb38 b38 0 -0.9
x39 d39 g39 0 b39 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd39 d39 0 1.2
vg39 g39 0 1.8
vb39 b39 0 -0.9
x40 d40 g40 0 b40 sky130_fd_pr__special_nfet_pass_lvt w=0.30 l=0.15
vd40 d40 0 1.5
vg40 g40 0 1.8
vb40 b40 0 -0.9
.op
.end
