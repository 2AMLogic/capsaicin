* The pinned sky130 `pfet_01v8_hvt` card at the `tt` corner at 125 C: the instances of
* `pinned_sky130_pfet_01v8_hvt_bins.sp`, one at the centre of every bin of the card, 198 bins,
* at a forward body bias: the drain at half the supply of the saturation deck, the gate at
* that supply and the body forward (`Vds = -0.9 V`, `Vgs = -1.8 V`, `Vbs = -0.35 V`),
* the forward body bias at which the body junction of no bin of the card moves the intrinsic
* body by the guard's `1e-4 V` at any corner or temperature; the first-bin decks of the family
* take 0.5 V.
* The MOSFET inside the wrapper is `msky130_fd_pr__pfet_01v8_hvt`.
* The centre of a bin is the geometric mean of its edges, so that no instance sits on one;
* the sizes are in micrometres, as the library's `.option scale=1u` sets.
* The model-card reader (`capsaicin-modelcard`) selects the corner section and the bin and
* evaluates the bin's expressions and geometry terms.
* The drain, gate and body sources are negated, as the main deck has them.
* Channel current and conductances use the docs/models.md tolerance and floors; the deck needs
* `CAPSAICIN_PDK_SKY130` and is skipped without it.
* observe: @m.x1.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x1.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x1.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x1.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x1.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x1.msky130_fd_pr__pfet_01v8_hvt[id] @m.x1.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x1.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x1.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x2.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x2.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x2.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x2.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x2.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x2.msky130_fd_pr__pfet_01v8_hvt[id] @m.x2.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x2.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x2.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x3.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x3.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x3.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x3.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x3.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x3.msky130_fd_pr__pfet_01v8_hvt[id] @m.x3.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x3.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x3.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x4.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x4.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x4.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x4.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x4.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x4.msky130_fd_pr__pfet_01v8_hvt[id] @m.x4.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x4.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x4.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x5.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x5.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x5.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x5.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x5.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x5.msky130_fd_pr__pfet_01v8_hvt[id] @m.x5.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x5.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x5.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x6.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x6.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x6.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x6.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x6.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x6.msky130_fd_pr__pfet_01v8_hvt[id] @m.x6.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x6.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x6.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x7.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x7.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x7.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x7.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x7.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x7.msky130_fd_pr__pfet_01v8_hvt[id] @m.x7.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x7.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x7.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x8.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x8.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x8.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x8.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x8.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x8.msky130_fd_pr__pfet_01v8_hvt[id] @m.x8.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x8.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x8.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x9.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x9.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x9.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x9.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x9.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x9.msky130_fd_pr__pfet_01v8_hvt[id] @m.x9.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x9.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x9.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x10.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x10.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x10.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x10.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x10.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x10.msky130_fd_pr__pfet_01v8_hvt[id] @m.x10.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x10.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x10.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x11.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x11.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x11.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x11.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x11.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x11.msky130_fd_pr__pfet_01v8_hvt[id] @m.x11.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x11.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x11.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x12.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x12.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x12.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x12.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x12.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x12.msky130_fd_pr__pfet_01v8_hvt[id] @m.x12.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x12.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x12.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x13.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x13.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x13.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x13.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x13.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x13.msky130_fd_pr__pfet_01v8_hvt[id] @m.x13.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x13.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x13.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x14.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x14.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x14.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x14.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x14.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x14.msky130_fd_pr__pfet_01v8_hvt[id] @m.x14.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x14.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x14.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x15.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x15.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x15.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x15.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x15.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x15.msky130_fd_pr__pfet_01v8_hvt[id] @m.x15.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x15.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x15.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x16.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x16.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x16.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x16.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x16.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x16.msky130_fd_pr__pfet_01v8_hvt[id] @m.x16.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x16.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x16.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x17.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x17.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x17.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x17.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x17.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x17.msky130_fd_pr__pfet_01v8_hvt[id] @m.x17.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x17.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x17.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x18.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x18.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x18.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x18.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x18.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x18.msky130_fd_pr__pfet_01v8_hvt[id] @m.x18.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x18.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x18.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x19.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x19.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x19.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x19.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x19.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x19.msky130_fd_pr__pfet_01v8_hvt[id] @m.x19.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x19.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x19.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x20.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x20.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x20.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x20.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x20.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x20.msky130_fd_pr__pfet_01v8_hvt[id] @m.x20.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x20.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x20.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x21.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x21.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x21.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x21.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x21.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x21.msky130_fd_pr__pfet_01v8_hvt[id] @m.x21.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x21.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x21.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x22.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x22.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x22.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x22.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x22.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x22.msky130_fd_pr__pfet_01v8_hvt[id] @m.x22.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x22.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x22.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x23.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x23.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x23.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x23.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x23.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x23.msky130_fd_pr__pfet_01v8_hvt[id] @m.x23.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x23.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x23.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x24.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x24.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x24.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x24.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x24.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x24.msky130_fd_pr__pfet_01v8_hvt[id] @m.x24.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x24.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x24.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x25.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x25.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x25.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x25.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x25.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x25.msky130_fd_pr__pfet_01v8_hvt[id] @m.x25.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x25.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x25.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x26.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x26.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x26.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x26.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x26.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x26.msky130_fd_pr__pfet_01v8_hvt[id] @m.x26.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x26.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x26.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x27.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x27.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x27.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x27.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x27.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x27.msky130_fd_pr__pfet_01v8_hvt[id] @m.x27.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x27.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x27.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x28.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x28.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x28.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x28.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x28.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x28.msky130_fd_pr__pfet_01v8_hvt[id] @m.x28.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x28.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x28.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x29.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x29.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x29.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x29.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x29.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x29.msky130_fd_pr__pfet_01v8_hvt[id] @m.x29.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x29.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x29.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x30.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x30.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x30.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x30.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x30.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x30.msky130_fd_pr__pfet_01v8_hvt[id] @m.x30.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x30.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x30.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x31.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x31.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x31.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x31.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x31.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x31.msky130_fd_pr__pfet_01v8_hvt[id] @m.x31.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x31.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x31.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x32.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x32.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x32.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x32.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x32.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x32.msky130_fd_pr__pfet_01v8_hvt[id] @m.x32.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x32.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x32.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x33.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x33.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x33.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x33.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x33.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x33.msky130_fd_pr__pfet_01v8_hvt[id] @m.x33.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x33.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x33.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x34.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x34.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x34.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x34.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x34.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x34.msky130_fd_pr__pfet_01v8_hvt[id] @m.x34.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x34.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x34.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x35.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x35.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x35.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x35.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x35.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x35.msky130_fd_pr__pfet_01v8_hvt[id] @m.x35.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x35.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x35.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x36.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x36.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x36.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x36.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x36.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x36.msky130_fd_pr__pfet_01v8_hvt[id] @m.x36.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x36.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x36.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x37.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x37.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x37.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x37.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x37.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x37.msky130_fd_pr__pfet_01v8_hvt[id] @m.x37.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x37.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x37.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x38.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x38.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x38.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x38.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x38.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x38.msky130_fd_pr__pfet_01v8_hvt[id] @m.x38.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x38.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x38.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x39.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x39.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x39.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x39.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x39.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x39.msky130_fd_pr__pfet_01v8_hvt[id] @m.x39.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x39.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x39.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x40.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x40.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x40.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x40.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x40.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x40.msky130_fd_pr__pfet_01v8_hvt[id] @m.x40.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x40.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x40.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x41.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x41.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x41.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x41.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x41.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x41.msky130_fd_pr__pfet_01v8_hvt[id] @m.x41.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x41.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x41.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x42.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x42.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x42.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x42.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x42.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x42.msky130_fd_pr__pfet_01v8_hvt[id] @m.x42.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x42.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x42.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x43.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x43.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x43.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x43.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x43.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x43.msky130_fd_pr__pfet_01v8_hvt[id] @m.x43.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x43.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x43.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x44.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x44.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x44.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x44.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x44.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x44.msky130_fd_pr__pfet_01v8_hvt[id] @m.x44.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x44.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x44.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x45.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x45.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x45.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x45.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x45.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x45.msky130_fd_pr__pfet_01v8_hvt[id] @m.x45.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x45.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x45.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x46.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x46.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x46.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x46.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x46.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x46.msky130_fd_pr__pfet_01v8_hvt[id] @m.x46.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x46.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x46.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x47.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x47.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x47.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x47.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x47.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x47.msky130_fd_pr__pfet_01v8_hvt[id] @m.x47.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x47.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x47.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x48.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x48.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x48.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x48.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x48.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x48.msky130_fd_pr__pfet_01v8_hvt[id] @m.x48.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x48.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x48.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x49.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x49.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x49.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x49.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x49.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x49.msky130_fd_pr__pfet_01v8_hvt[id] @m.x49.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x49.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x49.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x50.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x50.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x50.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x50.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x50.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x50.msky130_fd_pr__pfet_01v8_hvt[id] @m.x50.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x50.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x50.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x51.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x51.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x51.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x51.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x51.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x51.msky130_fd_pr__pfet_01v8_hvt[id] @m.x51.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x51.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x51.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x52.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x52.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x52.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x52.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x52.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x52.msky130_fd_pr__pfet_01v8_hvt[id] @m.x52.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x52.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x52.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x53.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x53.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x53.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x53.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x53.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x53.msky130_fd_pr__pfet_01v8_hvt[id] @m.x53.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x53.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x53.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x54.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x54.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x54.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x54.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x54.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x54.msky130_fd_pr__pfet_01v8_hvt[id] @m.x54.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x54.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x54.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x55.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x55.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x55.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x55.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x55.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x55.msky130_fd_pr__pfet_01v8_hvt[id] @m.x55.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x55.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x55.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x56.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x56.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x56.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x56.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x56.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x56.msky130_fd_pr__pfet_01v8_hvt[id] @m.x56.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x56.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x56.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x57.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x57.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x57.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x57.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x57.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x57.msky130_fd_pr__pfet_01v8_hvt[id] @m.x57.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x57.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x57.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x58.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x58.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x58.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x58.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x58.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x58.msky130_fd_pr__pfet_01v8_hvt[id] @m.x58.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x58.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x58.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x59.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x59.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x59.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x59.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x59.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x59.msky130_fd_pr__pfet_01v8_hvt[id] @m.x59.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x59.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x59.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x60.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x60.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x60.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x60.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x60.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x60.msky130_fd_pr__pfet_01v8_hvt[id] @m.x60.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x60.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x60.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x61.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x61.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x61.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x61.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x61.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x61.msky130_fd_pr__pfet_01v8_hvt[id] @m.x61.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x61.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x61.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x62.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x62.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x62.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x62.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x62.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x62.msky130_fd_pr__pfet_01v8_hvt[id] @m.x62.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x62.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x62.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x63.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x63.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x63.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x63.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x63.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x63.msky130_fd_pr__pfet_01v8_hvt[id] @m.x63.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x63.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x63.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x64.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x64.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x64.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x64.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x64.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x64.msky130_fd_pr__pfet_01v8_hvt[id] @m.x64.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x64.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x64.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x65.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x65.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x65.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x65.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x65.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x65.msky130_fd_pr__pfet_01v8_hvt[id] @m.x65.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x65.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x65.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x66.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x66.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x66.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x66.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x66.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x66.msky130_fd_pr__pfet_01v8_hvt[id] @m.x66.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x66.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x66.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x67.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x67.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x67.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x67.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x67.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x67.msky130_fd_pr__pfet_01v8_hvt[id] @m.x67.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x67.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x67.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x68.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x68.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x68.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x68.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x68.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x68.msky130_fd_pr__pfet_01v8_hvt[id] @m.x68.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x68.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x68.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x69.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x69.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x69.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x69.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x69.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x69.msky130_fd_pr__pfet_01v8_hvt[id] @m.x69.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x69.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x69.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x70.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x70.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x70.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x70.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x70.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x70.msky130_fd_pr__pfet_01v8_hvt[id] @m.x70.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x70.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x70.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x71.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x71.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x71.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x71.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x71.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x71.msky130_fd_pr__pfet_01v8_hvt[id] @m.x71.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x71.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x71.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x72.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x72.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x72.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x72.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x72.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x72.msky130_fd_pr__pfet_01v8_hvt[id] @m.x72.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x72.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x72.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x73.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x73.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x73.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x73.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x73.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x73.msky130_fd_pr__pfet_01v8_hvt[id] @m.x73.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x73.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x73.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x74.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x74.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x74.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x74.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x74.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x74.msky130_fd_pr__pfet_01v8_hvt[id] @m.x74.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x74.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x74.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x75.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x75.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x75.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x75.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x75.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x75.msky130_fd_pr__pfet_01v8_hvt[id] @m.x75.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x75.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x75.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x76.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x76.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x76.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x76.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x76.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x76.msky130_fd_pr__pfet_01v8_hvt[id] @m.x76.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x76.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x76.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x77.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x77.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x77.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x77.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x77.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x77.msky130_fd_pr__pfet_01v8_hvt[id] @m.x77.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x77.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x77.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x78.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x78.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x78.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x78.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x78.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x78.msky130_fd_pr__pfet_01v8_hvt[id] @m.x78.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x78.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x78.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x79.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x79.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x79.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x79.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x79.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x79.msky130_fd_pr__pfet_01v8_hvt[id] @m.x79.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x79.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x79.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x80.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x80.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x80.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x80.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x80.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x80.msky130_fd_pr__pfet_01v8_hvt[id] @m.x80.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x80.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x80.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x81.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x81.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x81.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x81.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x81.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x81.msky130_fd_pr__pfet_01v8_hvt[id] @m.x81.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x81.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x81.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x82.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x82.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x82.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x82.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x82.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x82.msky130_fd_pr__pfet_01v8_hvt[id] @m.x82.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x82.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x82.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x83.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x83.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x83.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x83.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x83.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x83.msky130_fd_pr__pfet_01v8_hvt[id] @m.x83.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x83.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x83.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x84.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x84.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x84.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x84.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x84.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x84.msky130_fd_pr__pfet_01v8_hvt[id] @m.x84.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x84.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x84.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x85.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x85.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x85.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x85.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x85.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x85.msky130_fd_pr__pfet_01v8_hvt[id] @m.x85.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x85.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x85.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x86.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x86.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x86.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x86.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x86.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x86.msky130_fd_pr__pfet_01v8_hvt[id] @m.x86.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x86.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x86.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x87.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x87.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x87.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x87.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x87.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x87.msky130_fd_pr__pfet_01v8_hvt[id] @m.x87.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x87.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x87.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x88.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x88.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x88.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x88.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x88.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x88.msky130_fd_pr__pfet_01v8_hvt[id] @m.x88.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x88.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x88.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x89.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x89.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x89.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x89.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x89.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x89.msky130_fd_pr__pfet_01v8_hvt[id] @m.x89.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x89.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x89.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x90.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x90.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x90.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x90.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x90.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x90.msky130_fd_pr__pfet_01v8_hvt[id] @m.x90.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x90.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x90.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x91.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x91.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x91.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x91.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x91.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x91.msky130_fd_pr__pfet_01v8_hvt[id] @m.x91.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x91.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x91.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x92.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x92.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x92.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x92.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x92.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x92.msky130_fd_pr__pfet_01v8_hvt[id] @m.x92.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x92.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x92.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x93.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x93.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x93.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x93.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x93.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x93.msky130_fd_pr__pfet_01v8_hvt[id] @m.x93.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x93.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x93.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x94.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x94.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x94.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x94.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x94.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x94.msky130_fd_pr__pfet_01v8_hvt[id] @m.x94.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x94.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x94.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x95.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x95.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x95.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x95.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x95.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x95.msky130_fd_pr__pfet_01v8_hvt[id] @m.x95.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x95.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x95.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x96.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x96.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x96.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x96.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x96.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x96.msky130_fd_pr__pfet_01v8_hvt[id] @m.x96.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x96.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x96.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x97.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x97.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x97.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x97.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x97.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x97.msky130_fd_pr__pfet_01v8_hvt[id] @m.x97.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x97.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x97.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x98.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x98.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x98.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x98.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x98.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x98.msky130_fd_pr__pfet_01v8_hvt[id] @m.x98.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x98.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x98.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x99.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x99.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x99.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x99.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x99.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x99.msky130_fd_pr__pfet_01v8_hvt[id] @m.x99.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x99.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x99.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x100.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x100.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x100.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x100.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x100.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x100.msky130_fd_pr__pfet_01v8_hvt[id] @m.x100.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x100.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x100.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x101.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x101.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x101.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x101.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x101.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x101.msky130_fd_pr__pfet_01v8_hvt[id] @m.x101.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x101.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x101.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x102.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x102.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x102.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x102.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x102.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x102.msky130_fd_pr__pfet_01v8_hvt[id] @m.x102.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x102.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x102.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x103.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x103.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x103.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x103.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x103.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x103.msky130_fd_pr__pfet_01v8_hvt[id] @m.x103.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x103.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x103.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x104.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x104.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x104.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x104.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x104.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x104.msky130_fd_pr__pfet_01v8_hvt[id] @m.x104.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x104.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x104.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x105.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x105.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x105.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x105.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x105.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x105.msky130_fd_pr__pfet_01v8_hvt[id] @m.x105.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x105.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x105.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x106.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x106.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x106.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x106.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x106.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x106.msky130_fd_pr__pfet_01v8_hvt[id] @m.x106.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x106.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x106.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x107.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x107.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x107.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x107.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x107.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x107.msky130_fd_pr__pfet_01v8_hvt[id] @m.x107.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x107.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x107.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x108.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x108.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x108.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x108.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x108.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x108.msky130_fd_pr__pfet_01v8_hvt[id] @m.x108.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x108.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x108.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x109.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x109.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x109.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x109.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x109.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x109.msky130_fd_pr__pfet_01v8_hvt[id] @m.x109.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x109.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x109.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x110.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x110.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x110.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x110.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x110.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x110.msky130_fd_pr__pfet_01v8_hvt[id] @m.x110.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x110.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x110.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x111.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x111.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x111.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x111.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x111.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x111.msky130_fd_pr__pfet_01v8_hvt[id] @m.x111.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x111.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x111.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x112.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x112.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x112.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x112.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x112.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x112.msky130_fd_pr__pfet_01v8_hvt[id] @m.x112.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x112.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x112.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x113.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x113.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x113.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x113.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x113.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x113.msky130_fd_pr__pfet_01v8_hvt[id] @m.x113.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x113.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x113.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x114.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x114.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x114.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x114.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x114.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x114.msky130_fd_pr__pfet_01v8_hvt[id] @m.x114.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x114.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x114.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x115.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x115.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x115.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x115.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x115.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x115.msky130_fd_pr__pfet_01v8_hvt[id] @m.x115.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x115.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x115.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x116.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x116.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x116.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x116.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x116.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x116.msky130_fd_pr__pfet_01v8_hvt[id] @m.x116.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x116.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x116.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x117.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x117.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x117.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x117.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x117.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x117.msky130_fd_pr__pfet_01v8_hvt[id] @m.x117.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x117.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x117.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x118.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x118.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x118.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x118.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x118.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x118.msky130_fd_pr__pfet_01v8_hvt[id] @m.x118.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x118.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x118.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x119.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x119.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x119.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x119.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x119.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x119.msky130_fd_pr__pfet_01v8_hvt[id] @m.x119.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x119.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x119.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x120.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x120.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x120.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x120.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x120.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x120.msky130_fd_pr__pfet_01v8_hvt[id] @m.x120.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x120.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x120.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x121.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x121.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x121.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x121.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x121.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x121.msky130_fd_pr__pfet_01v8_hvt[id] @m.x121.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x121.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x121.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x122.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x122.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x122.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x122.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x122.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x122.msky130_fd_pr__pfet_01v8_hvt[id] @m.x122.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x122.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x122.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x123.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x123.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x123.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x123.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x123.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x123.msky130_fd_pr__pfet_01v8_hvt[id] @m.x123.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x123.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x123.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x124.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x124.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x124.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x124.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x124.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x124.msky130_fd_pr__pfet_01v8_hvt[id] @m.x124.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x124.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x124.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x125.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x125.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x125.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x125.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x125.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x125.msky130_fd_pr__pfet_01v8_hvt[id] @m.x125.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x125.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x125.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x126.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x126.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x126.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x126.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x126.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x126.msky130_fd_pr__pfet_01v8_hvt[id] @m.x126.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x126.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x126.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x127.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x127.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x127.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x127.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x127.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x127.msky130_fd_pr__pfet_01v8_hvt[id] @m.x127.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x127.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x127.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x128.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x128.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x128.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x128.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x128.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x128.msky130_fd_pr__pfet_01v8_hvt[id] @m.x128.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x128.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x128.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x129.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x129.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x129.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x129.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x129.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x129.msky130_fd_pr__pfet_01v8_hvt[id] @m.x129.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x129.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x129.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x130.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x130.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x130.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x130.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x130.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x130.msky130_fd_pr__pfet_01v8_hvt[id] @m.x130.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x130.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x130.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x131.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x131.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x131.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x131.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x131.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x131.msky130_fd_pr__pfet_01v8_hvt[id] @m.x131.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x131.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x131.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x132.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x132.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x132.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x132.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x132.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x132.msky130_fd_pr__pfet_01v8_hvt[id] @m.x132.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x132.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x132.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x133.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x133.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x133.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x133.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x133.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x133.msky130_fd_pr__pfet_01v8_hvt[id] @m.x133.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x133.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x133.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x134.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x134.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x134.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x134.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x134.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x134.msky130_fd_pr__pfet_01v8_hvt[id] @m.x134.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x134.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x134.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x135.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x135.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x135.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x135.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x135.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x135.msky130_fd_pr__pfet_01v8_hvt[id] @m.x135.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x135.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x135.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x136.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x136.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x136.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x136.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x136.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x136.msky130_fd_pr__pfet_01v8_hvt[id] @m.x136.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x136.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x136.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x137.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x137.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x137.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x137.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x137.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x137.msky130_fd_pr__pfet_01v8_hvt[id] @m.x137.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x137.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x137.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x138.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x138.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x138.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x138.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x138.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x138.msky130_fd_pr__pfet_01v8_hvt[id] @m.x138.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x138.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x138.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x139.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x139.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x139.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x139.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x139.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x139.msky130_fd_pr__pfet_01v8_hvt[id] @m.x139.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x139.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x139.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x140.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x140.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x140.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x140.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x140.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x140.msky130_fd_pr__pfet_01v8_hvt[id] @m.x140.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x140.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x140.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x141.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x141.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x141.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x141.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x141.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x141.msky130_fd_pr__pfet_01v8_hvt[id] @m.x141.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x141.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x141.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x142.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x142.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x142.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x142.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x142.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x142.msky130_fd_pr__pfet_01v8_hvt[id] @m.x142.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x142.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x142.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x143.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x143.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x143.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x143.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x143.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x143.msky130_fd_pr__pfet_01v8_hvt[id] @m.x143.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x143.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x143.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x144.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x144.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x144.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x144.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x144.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x144.msky130_fd_pr__pfet_01v8_hvt[id] @m.x144.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x144.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x144.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x145.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x145.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x145.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x145.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x145.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x145.msky130_fd_pr__pfet_01v8_hvt[id] @m.x145.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x145.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x145.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x146.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x146.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x146.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x146.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x146.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x146.msky130_fd_pr__pfet_01v8_hvt[id] @m.x146.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x146.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x146.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x147.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x147.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x147.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x147.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x147.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x147.msky130_fd_pr__pfet_01v8_hvt[id] @m.x147.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x147.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x147.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x148.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x148.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x148.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x148.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x148.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x148.msky130_fd_pr__pfet_01v8_hvt[id] @m.x148.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x148.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x148.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x149.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x149.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x149.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x149.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x149.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x149.msky130_fd_pr__pfet_01v8_hvt[id] @m.x149.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x149.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x149.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x150.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x150.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x150.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x150.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x150.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x150.msky130_fd_pr__pfet_01v8_hvt[id] @m.x150.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x150.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x150.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x151.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x151.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x151.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x151.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x151.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x151.msky130_fd_pr__pfet_01v8_hvt[id] @m.x151.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x151.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x151.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x152.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x152.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x152.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x152.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x152.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x152.msky130_fd_pr__pfet_01v8_hvt[id] @m.x152.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x152.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x152.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x153.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x153.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x153.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x153.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x153.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x153.msky130_fd_pr__pfet_01v8_hvt[id] @m.x153.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x153.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x153.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x154.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x154.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x154.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x154.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x154.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x154.msky130_fd_pr__pfet_01v8_hvt[id] @m.x154.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x154.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x154.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x155.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x155.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x155.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x155.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x155.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x155.msky130_fd_pr__pfet_01v8_hvt[id] @m.x155.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x155.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x155.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x156.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x156.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x156.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x156.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x156.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x156.msky130_fd_pr__pfet_01v8_hvt[id] @m.x156.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x156.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x156.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x157.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x157.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x157.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x157.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x157.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x157.msky130_fd_pr__pfet_01v8_hvt[id] @m.x157.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x157.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x157.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x158.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x158.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x158.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x158.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x158.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x158.msky130_fd_pr__pfet_01v8_hvt[id] @m.x158.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x158.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x158.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x159.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x159.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x159.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x159.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x159.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x159.msky130_fd_pr__pfet_01v8_hvt[id] @m.x159.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x159.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x159.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x160.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x160.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x160.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x160.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x160.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x160.msky130_fd_pr__pfet_01v8_hvt[id] @m.x160.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x160.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x160.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x161.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x161.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x161.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x161.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x161.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x161.msky130_fd_pr__pfet_01v8_hvt[id] @m.x161.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x161.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x161.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x162.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x162.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x162.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x162.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x162.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x162.msky130_fd_pr__pfet_01v8_hvt[id] @m.x162.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x162.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x162.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x163.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x163.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x163.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x163.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x163.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x163.msky130_fd_pr__pfet_01v8_hvt[id] @m.x163.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x163.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x163.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x164.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x164.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x164.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x164.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x164.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x164.msky130_fd_pr__pfet_01v8_hvt[id] @m.x164.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x164.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x164.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x165.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x165.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x165.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x165.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x165.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x165.msky130_fd_pr__pfet_01v8_hvt[id] @m.x165.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x165.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x165.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x166.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x166.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x166.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x166.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x166.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x166.msky130_fd_pr__pfet_01v8_hvt[id] @m.x166.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x166.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x166.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x167.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x167.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x167.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x167.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x167.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x167.msky130_fd_pr__pfet_01v8_hvt[id] @m.x167.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x167.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x167.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x168.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x168.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x168.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x168.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x168.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x168.msky130_fd_pr__pfet_01v8_hvt[id] @m.x168.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x168.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x168.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x169.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x169.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x169.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x169.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x169.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x169.msky130_fd_pr__pfet_01v8_hvt[id] @m.x169.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x169.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x169.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x170.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x170.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x170.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x170.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x170.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x170.msky130_fd_pr__pfet_01v8_hvt[id] @m.x170.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x170.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x170.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x171.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x171.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x171.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x171.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x171.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x171.msky130_fd_pr__pfet_01v8_hvt[id] @m.x171.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x171.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x171.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x172.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x172.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x172.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x172.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x172.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x172.msky130_fd_pr__pfet_01v8_hvt[id] @m.x172.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x172.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x172.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x173.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x173.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x173.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x173.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x173.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x173.msky130_fd_pr__pfet_01v8_hvt[id] @m.x173.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x173.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x173.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x174.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x174.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x174.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x174.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x174.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x174.msky130_fd_pr__pfet_01v8_hvt[id] @m.x174.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x174.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x174.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x175.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x175.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x175.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x175.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x175.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x175.msky130_fd_pr__pfet_01v8_hvt[id] @m.x175.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x175.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x175.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x176.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x176.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x176.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x176.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x176.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x176.msky130_fd_pr__pfet_01v8_hvt[id] @m.x176.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x176.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x176.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x177.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x177.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x177.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x177.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x177.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x177.msky130_fd_pr__pfet_01v8_hvt[id] @m.x177.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x177.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x177.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x178.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x178.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x178.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x178.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x178.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x178.msky130_fd_pr__pfet_01v8_hvt[id] @m.x178.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x178.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x178.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x179.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x179.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x179.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x179.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x179.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x179.msky130_fd_pr__pfet_01v8_hvt[id] @m.x179.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x179.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x179.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x180.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x180.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x180.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x180.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x180.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x180.msky130_fd_pr__pfet_01v8_hvt[id] @m.x180.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x180.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x180.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x181.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x181.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x181.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x181.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x181.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x181.msky130_fd_pr__pfet_01v8_hvt[id] @m.x181.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x181.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x181.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x182.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x182.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x182.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x182.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x182.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x182.msky130_fd_pr__pfet_01v8_hvt[id] @m.x182.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x182.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x182.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x183.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x183.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x183.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x183.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x183.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x183.msky130_fd_pr__pfet_01v8_hvt[id] @m.x183.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x183.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x183.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x184.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x184.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x184.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x184.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x184.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x184.msky130_fd_pr__pfet_01v8_hvt[id] @m.x184.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x184.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x184.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x185.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x185.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x185.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x185.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x185.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x185.msky130_fd_pr__pfet_01v8_hvt[id] @m.x185.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x185.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x185.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x186.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x186.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x186.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x186.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x186.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x186.msky130_fd_pr__pfet_01v8_hvt[id] @m.x186.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x186.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x186.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x187.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x187.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x187.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x187.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x187.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x187.msky130_fd_pr__pfet_01v8_hvt[id] @m.x187.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x187.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x187.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x188.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x188.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x188.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x188.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x188.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x188.msky130_fd_pr__pfet_01v8_hvt[id] @m.x188.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x188.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x188.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x189.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x189.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x189.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x189.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x189.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x189.msky130_fd_pr__pfet_01v8_hvt[id] @m.x189.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x189.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x189.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x190.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x190.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x190.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x190.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x190.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x190.msky130_fd_pr__pfet_01v8_hvt[id] @m.x190.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x190.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x190.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x191.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x191.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x191.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x191.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x191.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x191.msky130_fd_pr__pfet_01v8_hvt[id] @m.x191.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x191.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x191.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x192.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x192.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x192.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x192.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x192.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x192.msky130_fd_pr__pfet_01v8_hvt[id] @m.x192.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x192.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x192.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x193.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x193.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x193.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x193.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x193.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x193.msky130_fd_pr__pfet_01v8_hvt[id] @m.x193.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x193.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x193.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x194.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x194.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x194.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x194.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x194.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x194.msky130_fd_pr__pfet_01v8_hvt[id] @m.x194.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x194.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x194.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x195.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x195.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x195.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x195.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x195.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x195.msky130_fd_pr__pfet_01v8_hvt[id] @m.x195.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x195.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x195.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x196.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x196.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x196.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x196.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x196.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x196.msky130_fd_pr__pfet_01v8_hvt[id] @m.x196.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x196.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x196.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x197.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x197.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x197.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x197.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x197.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x197.msky130_fd_pr__pfet_01v8_hvt[id] @m.x197.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x197.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x197.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x198.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x198.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x198.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x198.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x198.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x198.msky130_fd_pr__pfet_01v8_hvt[id] @m.x198.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x198.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x198.msky130_fd_pr__pfet_01v8_hvt[gmbs]
* reltol: 1e-3
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp 125
x1 d1 g1 0 b1 sky130_fd_pr__pfet_01v8_hvt w=0.3888 l=0.1643
vd1 d1 0 -0.9
vg1 g1 0 -1.8
vb1 b1 0 -0.35
x2 d2 g2 0 b2 sky130_fd_pr__pfet_01v8_hvt w=0.4762 l=0.1643
vd2 d2 0 -0.9
vg2 g2 0 -1.8
vb2 b2 0 -0.35
x3 d3 g3 0 b3 sky130_fd_pr__pfet_01v8_hvt w=0.545 l=0.1643
vd3 d3 0 -0.9
vg3 g3 0 -1.8
vb3 b3 0 -0.35
x4 d4 g4 0 b4 sky130_fd_pr__pfet_01v8_hvt w=0.5886 l=0.1643
vd4 d4 0 -0.9
vg4 g4 0 -1.8
vb4 b4 0 -0.35
x5 d5 g5 0 b5 sky130_fd_pr__pfet_01v8_hvt w=0.635 l=0.1643
vd5 d5 0 -0.9
vg5 g5 0 -1.8
vb5 b5 0 -0.35
x6 d6 g6 0 b6 sky130_fd_pr__pfet_01v8_hvt w=0.6693 l=0.1643
vd6 d6 0 -0.9
vg6 g6 0 -1.8
vb6 b6 0 -0.35
x7 d7 g7 0 b7 sky130_fd_pr__pfet_01v8_hvt w=0.7246 l=0.1643
vd7 d7 0 -0.9
vg7 g7 0 -1.8
vb7 b7 0 -0.35
x8 d8 g8 0 b8 sky130_fd_pr__pfet_01v8_hvt w=0.7697 l=0.1643
vd8 d8 0 -0.9
vg8 g8 0 -1.8
vb8 b8 0 -0.35
x9 d9 g9 0 b9 sky130_fd_pr__pfet_01v8_hvt w=0.8049 l=0.1643
vd9 d9 0 -0.9
vg9 g9 0 -1.8
vb9 b9 0 -0.35
x10 d10 g10 0 b10 sky130_fd_pr__pfet_01v8_hvt w=0.8299 l=0.1643
vd10 d10 0 -0.9
vg10 g10 0 -1.8
vb10 b10 0 -0.35
x11 d11 g11 0 b11 sky130_fd_pr__pfet_01v8_hvt w=0.8499 l=0.1643
vd11 d11 0 -0.9
vg11 g11 0 -1.8
vb11 b11 0 -0.35
x12 d12 g12 0 b12 sky130_fd_pr__pfet_01v8_hvt w=0.8991 l=0.1643
vd12 d12 0 -0.9
vg12 g12 0 -1.8
vb12 b12 0 -0.35
x13 d13 g13 0 b13 sky130_fd_pr__pfet_01v8_hvt w=0.9695 l=0.1643
vd13 d13 0 -0.9
vg13 g13 0 -1.8
vb13 b13 0 -0.35
x14 d14 g14 0 b14 sky130_fd_pr__pfet_01v8_hvt w=1.0583 l=0.1643
vd14 d14 0 -0.9
vg14 g14 0 -1.8
vb14 b14 0 -0.35
x15 d15 g15 0 b15 sky130_fd_pr__pfet_01v8_hvt w=1.1879 l=0.1643
vd15 d15 0 -0.9
vg15 g15 0 -1.8
vb15 b15 0 -0.35
x16 d16 g16 0 b16 sky130_fd_pr__pfet_01v8_hvt w=1.4419 l=0.1643
vd16 d16 0 -0.9
vg16 g16 0 -1.8
vb16 b16 0 -0.35
x17 d17 g17 0 b17 sky130_fd_pr__pfet_01v8_hvt w=1.6649 l=0.1643
vd17 d17 0 -0.9
vg17 g17 0 -1.8
vb17 b17 0 -0.35
x18 d18 g18 0 b18 sky130_fd_pr__pfet_01v8_hvt w=1.833 l=0.1643
vd18 d18 0 -0.9
vg18 g18 0 -1.8
vb18 b18 0 -0.35
x19 d19 g19 0 b19 sky130_fd_pr__pfet_01v8_hvt w=2.4495 l=0.1643
vd19 d19 0 -0.9
vg19 g19 0 -1.8
vb19 b19 0 -0.35
x20 d20 g20 0 b20 sky130_fd_pr__pfet_01v8_hvt w=3.873 l=0.1643
vd20 d20 0 -0.9
vg20 g20 0 -1.8
vb20 b20 0 -0.35
x21 d21 g21 0 b21 sky130_fd_pr__pfet_01v8_hvt w=5.9161 l=0.1643
vd21 d21 0 -0.9
vg21 g21 0 -1.8
vb21 b21 0 -0.35
x22 d22 g22 0 b22 sky130_fd_pr__pfet_01v8_hvt w=26.4575 l=0.1643
vd22 d22 0 -0.9
vg22 g22 0 -1.8
vb22 b22 0 -0.35
x23 d23 g23 0 b23 sky130_fd_pr__pfet_01v8_hvt w=0.3888 l=0.2121
vd23 d23 0 -0.9
vg23 g23 0 -1.8
vb23 b23 0 -0.35
x24 d24 g24 0 b24 sky130_fd_pr__pfet_01v8_hvt w=0.4762 l=0.2121
vd24 d24 0 -0.9
vg24 g24 0 -1.8
vb24 b24 0 -0.35
x25 d25 g25 0 b25 sky130_fd_pr__pfet_01v8_hvt w=0.545 l=0.2121
vd25 d25 0 -0.9
vg25 g25 0 -1.8
vb25 b25 0 -0.35
x26 d26 g26 0 b26 sky130_fd_pr__pfet_01v8_hvt w=0.5886 l=0.2121
vd26 d26 0 -0.9
vg26 g26 0 -1.8
vb26 b26 0 -0.35
x27 d27 g27 0 b27 sky130_fd_pr__pfet_01v8_hvt w=0.635 l=0.2121
vd27 d27 0 -0.9
vg27 g27 0 -1.8
vb27 b27 0 -0.35
x28 d28 g28 0 b28 sky130_fd_pr__pfet_01v8_hvt w=0.6693 l=0.2121
vd28 d28 0 -0.9
vg28 g28 0 -1.8
vb28 b28 0 -0.35
x29 d29 g29 0 b29 sky130_fd_pr__pfet_01v8_hvt w=0.7246 l=0.2121
vd29 d29 0 -0.9
vg29 g29 0 -1.8
vb29 b29 0 -0.35
x30 d30 g30 0 b30 sky130_fd_pr__pfet_01v8_hvt w=0.7697 l=0.2121
vd30 d30 0 -0.9
vg30 g30 0 -1.8
vb30 b30 0 -0.35
x31 d31 g31 0 b31 sky130_fd_pr__pfet_01v8_hvt w=0.8049 l=0.2121
vd31 d31 0 -0.9
vg31 g31 0 -1.8
vb31 b31 0 -0.35
x32 d32 g32 0 b32 sky130_fd_pr__pfet_01v8_hvt w=0.8299 l=0.2121
vd32 d32 0 -0.9
vg32 g32 0 -1.8
vb32 b32 0 -0.35
x33 d33 g33 0 b33 sky130_fd_pr__pfet_01v8_hvt w=0.8499 l=0.2121
vd33 d33 0 -0.9
vg33 g33 0 -1.8
vb33 b33 0 -0.35
x34 d34 g34 0 b34 sky130_fd_pr__pfet_01v8_hvt w=0.8991 l=0.2121
vd34 d34 0 -0.9
vg34 g34 0 -1.8
vb34 b34 0 -0.35
x35 d35 g35 0 b35 sky130_fd_pr__pfet_01v8_hvt w=0.9695 l=0.2121
vd35 d35 0 -0.9
vg35 g35 0 -1.8
vb35 b35 0 -0.35
x36 d36 g36 0 b36 sky130_fd_pr__pfet_01v8_hvt w=1.0583 l=0.2121
vd36 d36 0 -0.9
vg36 g36 0 -1.8
vb36 b36 0 -0.35
x37 d37 g37 0 b37 sky130_fd_pr__pfet_01v8_hvt w=1.1879 l=0.2121
vd37 d37 0 -0.9
vg37 g37 0 -1.8
vb37 b37 0 -0.35
x38 d38 g38 0 b38 sky130_fd_pr__pfet_01v8_hvt w=1.4419 l=0.2121
vd38 d38 0 -0.9
vg38 g38 0 -1.8
vb38 b38 0 -0.35
x39 d39 g39 0 b39 sky130_fd_pr__pfet_01v8_hvt w=1.6649 l=0.2121
vd39 d39 0 -0.9
vg39 g39 0 -1.8
vb39 b39 0 -0.35
x40 d40 g40 0 b40 sky130_fd_pr__pfet_01v8_hvt w=1.833 l=0.2121
vd40 d40 0 -0.9
vg40 g40 0 -1.8
vb40 b40 0 -0.35
x41 d41 g41 0 b41 sky130_fd_pr__pfet_01v8_hvt w=2.4495 l=0.2121
vd41 d41 0 -0.9
vg41 g41 0 -1.8
vb41 b41 0 -0.35
x42 d42 g42 0 b42 sky130_fd_pr__pfet_01v8_hvt w=3.873 l=0.2121
vd42 d42 0 -0.9
vg42 g42 0 -1.8
vb42 b42 0 -0.35
x43 d43 g43 0 b43 sky130_fd_pr__pfet_01v8_hvt w=5.9161 l=0.2121
vd43 d43 0 -0.9
vg43 g43 0 -1.8
vb43 b43 0 -0.35
x44 d44 g44 0 b44 sky130_fd_pr__pfet_01v8_hvt w=26.4575 l=0.2121
vd44 d44 0 -0.9
vg44 g44 0 -1.8
vb44 b44 0 -0.35
x45 d45 g45 0 b45 sky130_fd_pr__pfet_01v8_hvt w=0.3888 l=0.3536
vd45 d45 0 -0.9
vg45 g45 0 -1.8
vb45 b45 0 -0.35
x46 d46 g46 0 b46 sky130_fd_pr__pfet_01v8_hvt w=0.4762 l=0.3536
vd46 d46 0 -0.9
vg46 g46 0 -1.8
vb46 b46 0 -0.35
x47 d47 g47 0 b47 sky130_fd_pr__pfet_01v8_hvt w=0.545 l=0.3536
vd47 d47 0 -0.9
vg47 g47 0 -1.8
vb47 b47 0 -0.35
x48 d48 g48 0 b48 sky130_fd_pr__pfet_01v8_hvt w=0.5886 l=0.3536
vd48 d48 0 -0.9
vg48 g48 0 -1.8
vb48 b48 0 -0.35
x49 d49 g49 0 b49 sky130_fd_pr__pfet_01v8_hvt w=0.635 l=0.3536
vd49 d49 0 -0.9
vg49 g49 0 -1.8
vb49 b49 0 -0.35
x50 d50 g50 0 b50 sky130_fd_pr__pfet_01v8_hvt w=0.6693 l=0.3536
vd50 d50 0 -0.9
vg50 g50 0 -1.8
vb50 b50 0 -0.35
x51 d51 g51 0 b51 sky130_fd_pr__pfet_01v8_hvt w=0.7246 l=0.3536
vd51 d51 0 -0.9
vg51 g51 0 -1.8
vb51 b51 0 -0.35
x52 d52 g52 0 b52 sky130_fd_pr__pfet_01v8_hvt w=0.7697 l=0.3536
vd52 d52 0 -0.9
vg52 g52 0 -1.8
vb52 b52 0 -0.35
x53 d53 g53 0 b53 sky130_fd_pr__pfet_01v8_hvt w=0.8049 l=0.3536
vd53 d53 0 -0.9
vg53 g53 0 -1.8
vb53 b53 0 -0.35
x54 d54 g54 0 b54 sky130_fd_pr__pfet_01v8_hvt w=0.8299 l=0.3536
vd54 d54 0 -0.9
vg54 g54 0 -1.8
vb54 b54 0 -0.35
x55 d55 g55 0 b55 sky130_fd_pr__pfet_01v8_hvt w=0.8499 l=0.3536
vd55 d55 0 -0.9
vg55 g55 0 -1.8
vb55 b55 0 -0.35
x56 d56 g56 0 b56 sky130_fd_pr__pfet_01v8_hvt w=0.8991 l=0.3536
vd56 d56 0 -0.9
vg56 g56 0 -1.8
vb56 b56 0 -0.35
x57 d57 g57 0 b57 sky130_fd_pr__pfet_01v8_hvt w=0.9695 l=0.3536
vd57 d57 0 -0.9
vg57 g57 0 -1.8
vb57 b57 0 -0.35
x58 d58 g58 0 b58 sky130_fd_pr__pfet_01v8_hvt w=1.0583 l=0.3536
vd58 d58 0 -0.9
vg58 g58 0 -1.8
vb58 b58 0 -0.35
x59 d59 g59 0 b59 sky130_fd_pr__pfet_01v8_hvt w=1.1879 l=0.3536
vd59 d59 0 -0.9
vg59 g59 0 -1.8
vb59 b59 0 -0.35
x60 d60 g60 0 b60 sky130_fd_pr__pfet_01v8_hvt w=1.4419 l=0.3536
vd60 d60 0 -0.9
vg60 g60 0 -1.8
vb60 b60 0 -0.35
x61 d61 g61 0 b61 sky130_fd_pr__pfet_01v8_hvt w=1.6649 l=0.3536
vd61 d61 0 -0.9
vg61 g61 0 -1.8
vb61 b61 0 -0.35
x62 d62 g62 0 b62 sky130_fd_pr__pfet_01v8_hvt w=1.833 l=0.3536
vd62 d62 0 -0.9
vg62 g62 0 -1.8
vb62 b62 0 -0.35
x63 d63 g63 0 b63 sky130_fd_pr__pfet_01v8_hvt w=2.4495 l=0.3536
vd63 d63 0 -0.9
vg63 g63 0 -1.8
vb63 b63 0 -0.35
x64 d64 g64 0 b64 sky130_fd_pr__pfet_01v8_hvt w=3.873 l=0.3536
vd64 d64 0 -0.9
vg64 g64 0 -1.8
vb64 b64 0 -0.35
x65 d65 g65 0 b65 sky130_fd_pr__pfet_01v8_hvt w=5.9161 l=0.3536
vd65 d65 0 -0.9
vg65 g65 0 -1.8
vb65 b65 0 -0.35
x66 d66 g66 0 b66 sky130_fd_pr__pfet_01v8_hvt w=26.4575 l=0.3536
vd66 d66 0 -0.9
vg66 g66 0 -1.8
vb66 b66 0 -0.35
x67 d67 g67 0 b67 sky130_fd_pr__pfet_01v8_hvt w=0.3888 l=0.7071
vd67 d67 0 -0.9
vg67 g67 0 -1.8
vb67 b67 0 -0.35
x68 d68 g68 0 b68 sky130_fd_pr__pfet_01v8_hvt w=0.4762 l=0.7071
vd68 d68 0 -0.9
vg68 g68 0 -1.8
vb68 b68 0 -0.35
x69 d69 g69 0 b69 sky130_fd_pr__pfet_01v8_hvt w=0.545 l=0.7071
vd69 d69 0 -0.9
vg69 g69 0 -1.8
vb69 b69 0 -0.35
x70 d70 g70 0 b70 sky130_fd_pr__pfet_01v8_hvt w=0.5886 l=0.7071
vd70 d70 0 -0.9
vg70 g70 0 -1.8
vb70 b70 0 -0.35
x71 d71 g71 0 b71 sky130_fd_pr__pfet_01v8_hvt w=0.635 l=0.7071
vd71 d71 0 -0.9
vg71 g71 0 -1.8
vb71 b71 0 -0.35
x72 d72 g72 0 b72 sky130_fd_pr__pfet_01v8_hvt w=0.6693 l=0.7071
vd72 d72 0 -0.9
vg72 g72 0 -1.8
vb72 b72 0 -0.35
x73 d73 g73 0 b73 sky130_fd_pr__pfet_01v8_hvt w=0.7246 l=0.7071
vd73 d73 0 -0.9
vg73 g73 0 -1.8
vb73 b73 0 -0.35
x74 d74 g74 0 b74 sky130_fd_pr__pfet_01v8_hvt w=0.7697 l=0.7071
vd74 d74 0 -0.9
vg74 g74 0 -1.8
vb74 b74 0 -0.35
x75 d75 g75 0 b75 sky130_fd_pr__pfet_01v8_hvt w=0.8049 l=0.7071
vd75 d75 0 -0.9
vg75 g75 0 -1.8
vb75 b75 0 -0.35
x76 d76 g76 0 b76 sky130_fd_pr__pfet_01v8_hvt w=0.8299 l=0.7071
vd76 d76 0 -0.9
vg76 g76 0 -1.8
vb76 b76 0 -0.35
x77 d77 g77 0 b77 sky130_fd_pr__pfet_01v8_hvt w=0.8499 l=0.7071
vd77 d77 0 -0.9
vg77 g77 0 -1.8
vb77 b77 0 -0.35
x78 d78 g78 0 b78 sky130_fd_pr__pfet_01v8_hvt w=0.8991 l=0.7071
vd78 d78 0 -0.9
vg78 g78 0 -1.8
vb78 b78 0 -0.35
x79 d79 g79 0 b79 sky130_fd_pr__pfet_01v8_hvt w=0.9695 l=0.7071
vd79 d79 0 -0.9
vg79 g79 0 -1.8
vb79 b79 0 -0.35
x80 d80 g80 0 b80 sky130_fd_pr__pfet_01v8_hvt w=1.0583 l=0.7071
vd80 d80 0 -0.9
vg80 g80 0 -1.8
vb80 b80 0 -0.35
x81 d81 g81 0 b81 sky130_fd_pr__pfet_01v8_hvt w=1.1879 l=0.7071
vd81 d81 0 -0.9
vg81 g81 0 -1.8
vb81 b81 0 -0.35
x82 d82 g82 0 b82 sky130_fd_pr__pfet_01v8_hvt w=1.4419 l=0.7071
vd82 d82 0 -0.9
vg82 g82 0 -1.8
vb82 b82 0 -0.35
x83 d83 g83 0 b83 sky130_fd_pr__pfet_01v8_hvt w=1.6649 l=0.7071
vd83 d83 0 -0.9
vg83 g83 0 -1.8
vb83 b83 0 -0.35
x84 d84 g84 0 b84 sky130_fd_pr__pfet_01v8_hvt w=1.833 l=0.7071
vd84 d84 0 -0.9
vg84 g84 0 -1.8
vb84 b84 0 -0.35
x85 d85 g85 0 b85 sky130_fd_pr__pfet_01v8_hvt w=2.4495 l=0.7071
vd85 d85 0 -0.9
vg85 g85 0 -1.8
vb85 b85 0 -0.35
x86 d86 g86 0 b86 sky130_fd_pr__pfet_01v8_hvt w=3.873 l=0.7071
vd86 d86 0 -0.9
vg86 g86 0 -1.8
vb86 b86 0 -0.35
x87 d87 g87 0 b87 sky130_fd_pr__pfet_01v8_hvt w=5.9161 l=0.7071
vd87 d87 0 -0.9
vg87 g87 0 -1.8
vb87 b87 0 -0.35
x88 d88 g88 0 b88 sky130_fd_pr__pfet_01v8_hvt w=26.4575 l=0.7071
vd88 d88 0 -0.9
vg88 g88 0 -1.8
vb88 b88 0 -0.35
x89 d89 g89 0 b89 sky130_fd_pr__pfet_01v8_hvt w=0.3888 l=1.4142
vd89 d89 0 -0.9
vg89 g89 0 -1.8
vb89 b89 0 -0.35
x90 d90 g90 0 b90 sky130_fd_pr__pfet_01v8_hvt w=0.4762 l=1.4142
vd90 d90 0 -0.9
vg90 g90 0 -1.8
vb90 b90 0 -0.35
x91 d91 g91 0 b91 sky130_fd_pr__pfet_01v8_hvt w=0.545 l=1.4142
vd91 d91 0 -0.9
vg91 g91 0 -1.8
vb91 b91 0 -0.35
x92 d92 g92 0 b92 sky130_fd_pr__pfet_01v8_hvt w=0.5886 l=1.4142
vd92 d92 0 -0.9
vg92 g92 0 -1.8
vb92 b92 0 -0.35
x93 d93 g93 0 b93 sky130_fd_pr__pfet_01v8_hvt w=0.635 l=1.4142
vd93 d93 0 -0.9
vg93 g93 0 -1.8
vb93 b93 0 -0.35
x94 d94 g94 0 b94 sky130_fd_pr__pfet_01v8_hvt w=0.6693 l=1.4142
vd94 d94 0 -0.9
vg94 g94 0 -1.8
vb94 b94 0 -0.35
x95 d95 g95 0 b95 sky130_fd_pr__pfet_01v8_hvt w=0.7246 l=1.4142
vd95 d95 0 -0.9
vg95 g95 0 -1.8
vb95 b95 0 -0.35
x96 d96 g96 0 b96 sky130_fd_pr__pfet_01v8_hvt w=0.7697 l=1.4142
vd96 d96 0 -0.9
vg96 g96 0 -1.8
vb96 b96 0 -0.35
x97 d97 g97 0 b97 sky130_fd_pr__pfet_01v8_hvt w=0.8049 l=1.4142
vd97 d97 0 -0.9
vg97 g97 0 -1.8
vb97 b97 0 -0.35
x98 d98 g98 0 b98 sky130_fd_pr__pfet_01v8_hvt w=0.8299 l=1.4142
vd98 d98 0 -0.9
vg98 g98 0 -1.8
vb98 b98 0 -0.35
x99 d99 g99 0 b99 sky130_fd_pr__pfet_01v8_hvt w=0.8499 l=1.4142
vd99 d99 0 -0.9
vg99 g99 0 -1.8
vb99 b99 0 -0.35
x100 d100 g100 0 b100 sky130_fd_pr__pfet_01v8_hvt w=0.8991 l=1.4142
vd100 d100 0 -0.9
vg100 g100 0 -1.8
vb100 b100 0 -0.35
x101 d101 g101 0 b101 sky130_fd_pr__pfet_01v8_hvt w=0.9695 l=1.4142
vd101 d101 0 -0.9
vg101 g101 0 -1.8
vb101 b101 0 -0.35
x102 d102 g102 0 b102 sky130_fd_pr__pfet_01v8_hvt w=1.0583 l=1.4142
vd102 d102 0 -0.9
vg102 g102 0 -1.8
vb102 b102 0 -0.35
x103 d103 g103 0 b103 sky130_fd_pr__pfet_01v8_hvt w=1.1879 l=1.4142
vd103 d103 0 -0.9
vg103 g103 0 -1.8
vb103 b103 0 -0.35
x104 d104 g104 0 b104 sky130_fd_pr__pfet_01v8_hvt w=1.4419 l=1.4142
vd104 d104 0 -0.9
vg104 g104 0 -1.8
vb104 b104 0 -0.35
x105 d105 g105 0 b105 sky130_fd_pr__pfet_01v8_hvt w=1.6649 l=1.4142
vd105 d105 0 -0.9
vg105 g105 0 -1.8
vb105 b105 0 -0.35
x106 d106 g106 0 b106 sky130_fd_pr__pfet_01v8_hvt w=1.833 l=1.4142
vd106 d106 0 -0.9
vg106 g106 0 -1.8
vb106 b106 0 -0.35
x107 d107 g107 0 b107 sky130_fd_pr__pfet_01v8_hvt w=2.4495 l=1.4142
vd107 d107 0 -0.9
vg107 g107 0 -1.8
vb107 b107 0 -0.35
x108 d108 g108 0 b108 sky130_fd_pr__pfet_01v8_hvt w=3.873 l=1.4142
vd108 d108 0 -0.9
vg108 g108 0 -1.8
vb108 b108 0 -0.35
x109 d109 g109 0 b109 sky130_fd_pr__pfet_01v8_hvt w=5.9161 l=1.4142
vd109 d109 0 -0.9
vg109 g109 0 -1.8
vb109 b109 0 -0.35
x110 d110 g110 0 b110 sky130_fd_pr__pfet_01v8_hvt w=26.4575 l=1.4142
vd110 d110 0 -0.9
vg110 g110 0 -1.8
vb110 b110 0 -0.35
x111 d111 g111 0 b111 sky130_fd_pr__pfet_01v8_hvt w=0.3888 l=2.8284
vd111 d111 0 -0.9
vg111 g111 0 -1.8
vb111 b111 0 -0.35
x112 d112 g112 0 b112 sky130_fd_pr__pfet_01v8_hvt w=0.4762 l=2.8284
vd112 d112 0 -0.9
vg112 g112 0 -1.8
vb112 b112 0 -0.35
x113 d113 g113 0 b113 sky130_fd_pr__pfet_01v8_hvt w=0.545 l=2.8284
vd113 d113 0 -0.9
vg113 g113 0 -1.8
vb113 b113 0 -0.35
x114 d114 g114 0 b114 sky130_fd_pr__pfet_01v8_hvt w=0.5886 l=2.8284
vd114 d114 0 -0.9
vg114 g114 0 -1.8
vb114 b114 0 -0.35
x115 d115 g115 0 b115 sky130_fd_pr__pfet_01v8_hvt w=0.635 l=2.8284
vd115 d115 0 -0.9
vg115 g115 0 -1.8
vb115 b115 0 -0.35
x116 d116 g116 0 b116 sky130_fd_pr__pfet_01v8_hvt w=0.6693 l=2.8284
vd116 d116 0 -0.9
vg116 g116 0 -1.8
vb116 b116 0 -0.35
x117 d117 g117 0 b117 sky130_fd_pr__pfet_01v8_hvt w=0.7246 l=2.8284
vd117 d117 0 -0.9
vg117 g117 0 -1.8
vb117 b117 0 -0.35
x118 d118 g118 0 b118 sky130_fd_pr__pfet_01v8_hvt w=0.7697 l=2.8284
vd118 d118 0 -0.9
vg118 g118 0 -1.8
vb118 b118 0 -0.35
x119 d119 g119 0 b119 sky130_fd_pr__pfet_01v8_hvt w=0.8049 l=2.8284
vd119 d119 0 -0.9
vg119 g119 0 -1.8
vb119 b119 0 -0.35
x120 d120 g120 0 b120 sky130_fd_pr__pfet_01v8_hvt w=0.8299 l=2.8284
vd120 d120 0 -0.9
vg120 g120 0 -1.8
vb120 b120 0 -0.35
x121 d121 g121 0 b121 sky130_fd_pr__pfet_01v8_hvt w=0.8499 l=2.8284
vd121 d121 0 -0.9
vg121 g121 0 -1.8
vb121 b121 0 -0.35
x122 d122 g122 0 b122 sky130_fd_pr__pfet_01v8_hvt w=0.8991 l=2.8284
vd122 d122 0 -0.9
vg122 g122 0 -1.8
vb122 b122 0 -0.35
x123 d123 g123 0 b123 sky130_fd_pr__pfet_01v8_hvt w=0.9695 l=2.8284
vd123 d123 0 -0.9
vg123 g123 0 -1.8
vb123 b123 0 -0.35
x124 d124 g124 0 b124 sky130_fd_pr__pfet_01v8_hvt w=1.0583 l=2.8284
vd124 d124 0 -0.9
vg124 g124 0 -1.8
vb124 b124 0 -0.35
x125 d125 g125 0 b125 sky130_fd_pr__pfet_01v8_hvt w=1.1879 l=2.8284
vd125 d125 0 -0.9
vg125 g125 0 -1.8
vb125 b125 0 -0.35
x126 d126 g126 0 b126 sky130_fd_pr__pfet_01v8_hvt w=1.4419 l=2.8284
vd126 d126 0 -0.9
vg126 g126 0 -1.8
vb126 b126 0 -0.35
x127 d127 g127 0 b127 sky130_fd_pr__pfet_01v8_hvt w=1.6649 l=2.8284
vd127 d127 0 -0.9
vg127 g127 0 -1.8
vb127 b127 0 -0.35
x128 d128 g128 0 b128 sky130_fd_pr__pfet_01v8_hvt w=1.833 l=2.8284
vd128 d128 0 -0.9
vg128 g128 0 -1.8
vb128 b128 0 -0.35
x129 d129 g129 0 b129 sky130_fd_pr__pfet_01v8_hvt w=2.4495 l=2.8284
vd129 d129 0 -0.9
vg129 g129 0 -1.8
vb129 b129 0 -0.35
x130 d130 g130 0 b130 sky130_fd_pr__pfet_01v8_hvt w=3.873 l=2.8284
vd130 d130 0 -0.9
vg130 g130 0 -1.8
vb130 b130 0 -0.35
x131 d131 g131 0 b131 sky130_fd_pr__pfet_01v8_hvt w=5.9161 l=2.8284
vd131 d131 0 -0.9
vg131 g131 0 -1.8
vb131 b131 0 -0.35
x132 d132 g132 0 b132 sky130_fd_pr__pfet_01v8_hvt w=26.4575 l=2.8284
vd132 d132 0 -0.9
vg132 g132 0 -1.8
vb132 b132 0 -0.35
x133 d133 g133 0 b133 sky130_fd_pr__pfet_01v8_hvt w=0.3888 l=5.6569
vd133 d133 0 -0.9
vg133 g133 0 -1.8
vb133 b133 0 -0.35
x134 d134 g134 0 b134 sky130_fd_pr__pfet_01v8_hvt w=0.4762 l=5.6569
vd134 d134 0 -0.9
vg134 g134 0 -1.8
vb134 b134 0 -0.35
x135 d135 g135 0 b135 sky130_fd_pr__pfet_01v8_hvt w=0.545 l=5.6569
vd135 d135 0 -0.9
vg135 g135 0 -1.8
vb135 b135 0 -0.35
x136 d136 g136 0 b136 sky130_fd_pr__pfet_01v8_hvt w=0.5886 l=5.6569
vd136 d136 0 -0.9
vg136 g136 0 -1.8
vb136 b136 0 -0.35
x137 d137 g137 0 b137 sky130_fd_pr__pfet_01v8_hvt w=0.635 l=5.6569
vd137 d137 0 -0.9
vg137 g137 0 -1.8
vb137 b137 0 -0.35
x138 d138 g138 0 b138 sky130_fd_pr__pfet_01v8_hvt w=0.6693 l=5.6569
vd138 d138 0 -0.9
vg138 g138 0 -1.8
vb138 b138 0 -0.35
x139 d139 g139 0 b139 sky130_fd_pr__pfet_01v8_hvt w=0.7246 l=5.6569
vd139 d139 0 -0.9
vg139 g139 0 -1.8
vb139 b139 0 -0.35
x140 d140 g140 0 b140 sky130_fd_pr__pfet_01v8_hvt w=0.7697 l=5.6569
vd140 d140 0 -0.9
vg140 g140 0 -1.8
vb140 b140 0 -0.35
x141 d141 g141 0 b141 sky130_fd_pr__pfet_01v8_hvt w=0.8049 l=5.6569
vd141 d141 0 -0.9
vg141 g141 0 -1.8
vb141 b141 0 -0.35
x142 d142 g142 0 b142 sky130_fd_pr__pfet_01v8_hvt w=0.8299 l=5.6569
vd142 d142 0 -0.9
vg142 g142 0 -1.8
vb142 b142 0 -0.35
x143 d143 g143 0 b143 sky130_fd_pr__pfet_01v8_hvt w=0.8499 l=5.6569
vd143 d143 0 -0.9
vg143 g143 0 -1.8
vb143 b143 0 -0.35
x144 d144 g144 0 b144 sky130_fd_pr__pfet_01v8_hvt w=0.8991 l=5.6569
vd144 d144 0 -0.9
vg144 g144 0 -1.8
vb144 b144 0 -0.35
x145 d145 g145 0 b145 sky130_fd_pr__pfet_01v8_hvt w=0.9695 l=5.6569
vd145 d145 0 -0.9
vg145 g145 0 -1.8
vb145 b145 0 -0.35
x146 d146 g146 0 b146 sky130_fd_pr__pfet_01v8_hvt w=1.0583 l=5.6569
vd146 d146 0 -0.9
vg146 g146 0 -1.8
vb146 b146 0 -0.35
x147 d147 g147 0 b147 sky130_fd_pr__pfet_01v8_hvt w=1.1879 l=5.6569
vd147 d147 0 -0.9
vg147 g147 0 -1.8
vb147 b147 0 -0.35
x148 d148 g148 0 b148 sky130_fd_pr__pfet_01v8_hvt w=1.4419 l=5.6569
vd148 d148 0 -0.9
vg148 g148 0 -1.8
vb148 b148 0 -0.35
x149 d149 g149 0 b149 sky130_fd_pr__pfet_01v8_hvt w=1.6649 l=5.6569
vd149 d149 0 -0.9
vg149 g149 0 -1.8
vb149 b149 0 -0.35
x150 d150 g150 0 b150 sky130_fd_pr__pfet_01v8_hvt w=1.833 l=5.6569
vd150 d150 0 -0.9
vg150 g150 0 -1.8
vb150 b150 0 -0.35
x151 d151 g151 0 b151 sky130_fd_pr__pfet_01v8_hvt w=2.4495 l=5.6569
vd151 d151 0 -0.9
vg151 g151 0 -1.8
vb151 b151 0 -0.35
x152 d152 g152 0 b152 sky130_fd_pr__pfet_01v8_hvt w=3.873 l=5.6569
vd152 d152 0 -0.9
vg152 g152 0 -1.8
vb152 b152 0 -0.35
x153 d153 g153 0 b153 sky130_fd_pr__pfet_01v8_hvt w=5.9161 l=5.6569
vd153 d153 0 -0.9
vg153 g153 0 -1.8
vb153 b153 0 -0.35
x154 d154 g154 0 b154 sky130_fd_pr__pfet_01v8_hvt w=26.4575 l=5.6569
vd154 d154 0 -0.9
vg154 g154 0 -1.8
vb154 b154 0 -0.35
x155 d155 g155 0 b155 sky130_fd_pr__pfet_01v8_hvt w=0.3888 l=12.6491
vd155 d155 0 -0.9
vg155 g155 0 -1.8
vb155 b155 0 -0.35
x156 d156 g156 0 b156 sky130_fd_pr__pfet_01v8_hvt w=0.4762 l=12.6491
vd156 d156 0 -0.9
vg156 g156 0 -1.8
vb156 b156 0 -0.35
x157 d157 g157 0 b157 sky130_fd_pr__pfet_01v8_hvt w=0.545 l=12.6491
vd157 d157 0 -0.9
vg157 g157 0 -1.8
vb157 b157 0 -0.35
x158 d158 g158 0 b158 sky130_fd_pr__pfet_01v8_hvt w=0.5886 l=12.6491
vd158 d158 0 -0.9
vg158 g158 0 -1.8
vb158 b158 0 -0.35
x159 d159 g159 0 b159 sky130_fd_pr__pfet_01v8_hvt w=0.635 l=12.6491
vd159 d159 0 -0.9
vg159 g159 0 -1.8
vb159 b159 0 -0.35
x160 d160 g160 0 b160 sky130_fd_pr__pfet_01v8_hvt w=0.6693 l=12.6491
vd160 d160 0 -0.9
vg160 g160 0 -1.8
vb160 b160 0 -0.35
x161 d161 g161 0 b161 sky130_fd_pr__pfet_01v8_hvt w=0.7246 l=12.6491
vd161 d161 0 -0.9
vg161 g161 0 -1.8
vb161 b161 0 -0.35
x162 d162 g162 0 b162 sky130_fd_pr__pfet_01v8_hvt w=0.7697 l=12.6491
vd162 d162 0 -0.9
vg162 g162 0 -1.8
vb162 b162 0 -0.35
x163 d163 g163 0 b163 sky130_fd_pr__pfet_01v8_hvt w=0.8049 l=12.6491
vd163 d163 0 -0.9
vg163 g163 0 -1.8
vb163 b163 0 -0.35
x164 d164 g164 0 b164 sky130_fd_pr__pfet_01v8_hvt w=0.8299 l=12.6491
vd164 d164 0 -0.9
vg164 g164 0 -1.8
vb164 b164 0 -0.35
x165 d165 g165 0 b165 sky130_fd_pr__pfet_01v8_hvt w=0.8499 l=12.6491
vd165 d165 0 -0.9
vg165 g165 0 -1.8
vb165 b165 0 -0.35
x166 d166 g166 0 b166 sky130_fd_pr__pfet_01v8_hvt w=0.8991 l=12.6491
vd166 d166 0 -0.9
vg166 g166 0 -1.8
vb166 b166 0 -0.35
x167 d167 g167 0 b167 sky130_fd_pr__pfet_01v8_hvt w=0.9695 l=12.6491
vd167 d167 0 -0.9
vg167 g167 0 -1.8
vb167 b167 0 -0.35
x168 d168 g168 0 b168 sky130_fd_pr__pfet_01v8_hvt w=1.0583 l=12.6491
vd168 d168 0 -0.9
vg168 g168 0 -1.8
vb168 b168 0 -0.35
x169 d169 g169 0 b169 sky130_fd_pr__pfet_01v8_hvt w=1.1879 l=12.6491
vd169 d169 0 -0.9
vg169 g169 0 -1.8
vb169 b169 0 -0.35
x170 d170 g170 0 b170 sky130_fd_pr__pfet_01v8_hvt w=1.4419 l=12.6491
vd170 d170 0 -0.9
vg170 g170 0 -1.8
vb170 b170 0 -0.35
x171 d171 g171 0 b171 sky130_fd_pr__pfet_01v8_hvt w=1.6649 l=12.6491
vd171 d171 0 -0.9
vg171 g171 0 -1.8
vb171 b171 0 -0.35
x172 d172 g172 0 b172 sky130_fd_pr__pfet_01v8_hvt w=1.833 l=12.6491
vd172 d172 0 -0.9
vg172 g172 0 -1.8
vb172 b172 0 -0.35
x173 d173 g173 0 b173 sky130_fd_pr__pfet_01v8_hvt w=2.4495 l=12.6491
vd173 d173 0 -0.9
vg173 g173 0 -1.8
vb173 b173 0 -0.35
x174 d174 g174 0 b174 sky130_fd_pr__pfet_01v8_hvt w=3.873 l=12.6491
vd174 d174 0 -0.9
vg174 g174 0 -1.8
vb174 b174 0 -0.35
x175 d175 g175 0 b175 sky130_fd_pr__pfet_01v8_hvt w=5.9161 l=12.6491
vd175 d175 0 -0.9
vg175 g175 0 -1.8
vb175 b175 0 -0.35
x176 d176 g176 0 b176 sky130_fd_pr__pfet_01v8_hvt w=26.4575 l=12.6491
vd176 d176 0 -0.9
vg176 g176 0 -1.8
vb176 b176 0 -0.35
x177 d177 g177 0 b177 sky130_fd_pr__pfet_01v8_hvt w=0.3888 l=44.7214
vd177 d177 0 -0.9
vg177 g177 0 -1.8
vb177 b177 0 -0.35
x178 d178 g178 0 b178 sky130_fd_pr__pfet_01v8_hvt w=0.4762 l=44.7214
vd178 d178 0 -0.9
vg178 g178 0 -1.8
vb178 b178 0 -0.35
x179 d179 g179 0 b179 sky130_fd_pr__pfet_01v8_hvt w=0.545 l=44.7214
vd179 d179 0 -0.9
vg179 g179 0 -1.8
vb179 b179 0 -0.35
x180 d180 g180 0 b180 sky130_fd_pr__pfet_01v8_hvt w=0.5886 l=44.7214
vd180 d180 0 -0.9
vg180 g180 0 -1.8
vb180 b180 0 -0.35
x181 d181 g181 0 b181 sky130_fd_pr__pfet_01v8_hvt w=0.635 l=44.7214
vd181 d181 0 -0.9
vg181 g181 0 -1.8
vb181 b181 0 -0.35
x182 d182 g182 0 b182 sky130_fd_pr__pfet_01v8_hvt w=0.6693 l=44.7214
vd182 d182 0 -0.9
vg182 g182 0 -1.8
vb182 b182 0 -0.35
x183 d183 g183 0 b183 sky130_fd_pr__pfet_01v8_hvt w=0.7246 l=44.7214
vd183 d183 0 -0.9
vg183 g183 0 -1.8
vb183 b183 0 -0.35
x184 d184 g184 0 b184 sky130_fd_pr__pfet_01v8_hvt w=0.7697 l=44.7214
vd184 d184 0 -0.9
vg184 g184 0 -1.8
vb184 b184 0 -0.35
x185 d185 g185 0 b185 sky130_fd_pr__pfet_01v8_hvt w=0.8049 l=44.7214
vd185 d185 0 -0.9
vg185 g185 0 -1.8
vb185 b185 0 -0.35
x186 d186 g186 0 b186 sky130_fd_pr__pfet_01v8_hvt w=0.8299 l=44.7214
vd186 d186 0 -0.9
vg186 g186 0 -1.8
vb186 b186 0 -0.35
x187 d187 g187 0 b187 sky130_fd_pr__pfet_01v8_hvt w=0.8499 l=44.7214
vd187 d187 0 -0.9
vg187 g187 0 -1.8
vb187 b187 0 -0.35
x188 d188 g188 0 b188 sky130_fd_pr__pfet_01v8_hvt w=0.8991 l=44.7214
vd188 d188 0 -0.9
vg188 g188 0 -1.8
vb188 b188 0 -0.35
x189 d189 g189 0 b189 sky130_fd_pr__pfet_01v8_hvt w=0.9695 l=44.7214
vd189 d189 0 -0.9
vg189 g189 0 -1.8
vb189 b189 0 -0.35
x190 d190 g190 0 b190 sky130_fd_pr__pfet_01v8_hvt w=1.0583 l=44.7214
vd190 d190 0 -0.9
vg190 g190 0 -1.8
vb190 b190 0 -0.35
x191 d191 g191 0 b191 sky130_fd_pr__pfet_01v8_hvt w=1.1879 l=44.7214
vd191 d191 0 -0.9
vg191 g191 0 -1.8
vb191 b191 0 -0.35
x192 d192 g192 0 b192 sky130_fd_pr__pfet_01v8_hvt w=1.4419 l=44.7214
vd192 d192 0 -0.9
vg192 g192 0 -1.8
vb192 b192 0 -0.35
x193 d193 g193 0 b193 sky130_fd_pr__pfet_01v8_hvt w=1.6649 l=44.7214
vd193 d193 0 -0.9
vg193 g193 0 -1.8
vb193 b193 0 -0.35
x194 d194 g194 0 b194 sky130_fd_pr__pfet_01v8_hvt w=1.833 l=44.7214
vd194 d194 0 -0.9
vg194 g194 0 -1.8
vb194 b194 0 -0.35
x195 d195 g195 0 b195 sky130_fd_pr__pfet_01v8_hvt w=2.4495 l=44.7214
vd195 d195 0 -0.9
vg195 g195 0 -1.8
vb195 b195 0 -0.35
x196 d196 g196 0 b196 sky130_fd_pr__pfet_01v8_hvt w=3.873 l=44.7214
vd196 d196 0 -0.9
vg196 g196 0 -1.8
vb196 b196 0 -0.35
x197 d197 g197 0 b197 sky130_fd_pr__pfet_01v8_hvt w=5.9161 l=44.7214
vd197 d197 0 -0.9
vg197 g197 0 -1.8
vb197 b197 0 -0.35
x198 d198 g198 0 b198 sky130_fd_pr__pfet_01v8_hvt w=26.4575 l=44.7214
vd198 d198 0 -0.9
vg198 g198 0 -1.8
vb198 b198 0 -0.35
.op
.end
