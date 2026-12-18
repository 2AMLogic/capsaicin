* The pinned sky130 RF cells with series resistors: the seven `aF` cells of `rf_nfet_01v8_lvt`
* at the `tt` corner and -40 C (docs/bsim4.md, the cells with series resistors). The
* entry point of the library carries them: `models/all.spice`, which `sky130.lib.spice` includes,
* includes `rf_nfet_01v8_lvt.pm3.spice`. Each cell puts a gate, a drain and a source resistor
* and three capacitors around the standard wrapper `nfet_01v8_lvt`, with two, four or eight
* fingers of 0.42, 0.84 or 3.00 um, the stress distances of the RF cells (`sa = sb = 0.28 um`,
* `sd = 0.28 um`) and its junction areas and perimeters; no diffusion squares. The card is an
* `rdsmod = 0` card, so the cell's resistors are the only terminal resistances. The model-card
* reader reports them and the harness solves the MOSFET's biases behind them: the channel
* current crosses the source resistor and, with the substrate current, the drain resistor, and
* the gate carries no direct current. The cells bin on the width per finger, which the oracle
* does under HSPICE compatibility alone, so the deck carries `* ngbehavior: hsa`. The MOSFET
* inside the cells is `msky130_fd_pr__nfet_01v8_lvt`, under the cell's call; the oracle prints
* both in lower case, as the observe line has them. The biases cycle over the cells: linear and
* saturation bias, mid overdrive, reverse and forward body bias, the off state and subthreshold;
* the first cell is then taken at the other six, and in reverse operation, its drain port at
* ground and its source port at the supply. Channel current and conductances use the
* docs/models.md tolerance and floors. The deck needs `CAPSAICIN_PDK_SKY130` and is skipped
* without it.
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp -40
* observe: @m.x1.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x1.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x1.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x1.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x1.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x1.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[id] @m.x1.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x1.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x1.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x2.xsky130_fd_pr__rf_nfet_01v8_lvt_af04w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x2.xsky130_fd_pr__rf_nfet_01v8_lvt_af04w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x2.xsky130_fd_pr__rf_nfet_01v8_lvt_af04w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x2.xsky130_fd_pr__rf_nfet_01v8_lvt_af04w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x2.xsky130_fd_pr__rf_nfet_01v8_lvt_af04w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x2.xsky130_fd_pr__rf_nfet_01v8_lvt_af04w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[id] @m.x2.xsky130_fd_pr__rf_nfet_01v8_lvt_af04w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x2.xsky130_fd_pr__rf_nfet_01v8_lvt_af04w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x2.xsky130_fd_pr__rf_nfet_01v8_lvt_af04w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x3.xsky130_fd_pr__rf_nfet_01v8_lvt_af04w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x3.xsky130_fd_pr__rf_nfet_01v8_lvt_af04w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x3.xsky130_fd_pr__rf_nfet_01v8_lvt_af04w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x3.xsky130_fd_pr__rf_nfet_01v8_lvt_af04w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x3.xsky130_fd_pr__rf_nfet_01v8_lvt_af04w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x3.xsky130_fd_pr__rf_nfet_01v8_lvt_af04w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[id] @m.x3.xsky130_fd_pr__rf_nfet_01v8_lvt_af04w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x3.xsky130_fd_pr__rf_nfet_01v8_lvt_af04w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x3.xsky130_fd_pr__rf_nfet_01v8_lvt_af04w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x4.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p42l0p15.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x4.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p42l0p15.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x4.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p42l0p15.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x4.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p42l0p15.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x4.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p42l0p15.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x4.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p42l0p15.msky130_fd_pr__nfet_01v8_lvt[id] @m.x4.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p42l0p15.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x4.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p42l0p15.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x4.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p42l0p15.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x5.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x5.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x5.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x5.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x5.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x5.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[id] @m.x5.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x5.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x5.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x6.xsky130_fd_pr__rf_nfet_01v8_lvt_af08w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x6.xsky130_fd_pr__rf_nfet_01v8_lvt_af08w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x6.xsky130_fd_pr__rf_nfet_01v8_lvt_af08w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x6.xsky130_fd_pr__rf_nfet_01v8_lvt_af08w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x6.xsky130_fd_pr__rf_nfet_01v8_lvt_af08w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x6.xsky130_fd_pr__rf_nfet_01v8_lvt_af08w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[id] @m.x6.xsky130_fd_pr__rf_nfet_01v8_lvt_af08w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x6.xsky130_fd_pr__rf_nfet_01v8_lvt_af08w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x6.xsky130_fd_pr__rf_nfet_01v8_lvt_af08w3p00l0p15.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x7.xsky130_fd_pr__rf_nfet_01v8_lvt_af08w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x7.xsky130_fd_pr__rf_nfet_01v8_lvt_af08w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x7.xsky130_fd_pr__rf_nfet_01v8_lvt_af08w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x7.xsky130_fd_pr__rf_nfet_01v8_lvt_af08w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x7.xsky130_fd_pr__rf_nfet_01v8_lvt_af08w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x7.xsky130_fd_pr__rf_nfet_01v8_lvt_af08w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[id] @m.x7.xsky130_fd_pr__rf_nfet_01v8_lvt_af08w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x7.xsky130_fd_pr__rf_nfet_01v8_lvt_af08w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x7.xsky130_fd_pr__rf_nfet_01v8_lvt_af08w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x8.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x8.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x8.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x8.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x8.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x8.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[id] @m.x8.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x8.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x8.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x9.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x9.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x9.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x9.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x9.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x9.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[id] @m.x9.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x9.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x9.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x10.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x10.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x10.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x10.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x10.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x10.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[id] @m.x10.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x10.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x10.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x11.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x11.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x11.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x11.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x11.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x11.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[id] @m.x11.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x11.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x11.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x12.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x12.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x12.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x12.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x12.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x12.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[id] @m.x12.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x12.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x12.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x13.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x13.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x13.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x13.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x13.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x13.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[id] @m.x13.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x13.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x13.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gmbs] @m.x14.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vth] @m.x14.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vgsteff] @m.x14.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vdsat] @m.x14.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[vdseff] @m.x14.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[isub] @m.x14.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[id] @m.x14.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gm] @m.x14.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gds] @m.x14.xsky130_fd_pr__rf_nfet_01v8_lvt_af02w0p84l0p15.msky130_fd_pr__nfet_01v8_lvt[gmbs]
* ngbehavior: hsa
* reltol: 1e-3
x1 d1 g1 0 b1 sky130_fd_pr__rf_nfet_01v8_lvt_aF02W0p84L0p15
v1d d1 0 0.05
v1g g1 0 1.80
v1b b1 0 0.0
x2 d2 g2 0 b2 sky130_fd_pr__rf_nfet_01v8_lvt_aF04W0p84L0p15
v2d d2 0 1.80
v2g g2 0 1.80
v2b b2 0 0.0
x3 d3 g3 0 b3 sky130_fd_pr__rf_nfet_01v8_lvt_aF04W3p00L0p15
v3d d3 0 1.80
v3g g3 0 0.90
v3b b3 0 0.0
x4 d4 g4 0 b4 sky130_fd_pr__rf_nfet_01v8_lvt_aF02W0p42L0p15
v4d d4 0 1.80
v4g g4 0 1.80
v4b b4 0 -0.90
x5 d5 g5 0 b5 sky130_fd_pr__rf_nfet_01v8_lvt_aF02W3p00L0p15
v5d d5 0 0.90
v5g g5 0 1.80
v5b b5 0 0.50
x6 d6 g6 0 b6 sky130_fd_pr__rf_nfet_01v8_lvt_aF08W3p00L0p15
v6d d6 0 1.80
v6g g6 0 0.0
v6b b6 0 0.0
x7 d7 g7 0 b7 sky130_fd_pr__rf_nfet_01v8_lvt_aF08W0p84L0p15
v7d d7 0 1.80
v7g g7 0 0.50
v7b b7 0 0.0
x8 d8 g8 0 b8 sky130_fd_pr__rf_nfet_01v8_lvt_aF02W0p84L0p15
v8d d8 0 1.80
v8g g8 0 1.80
v8b b8 0 0.0
x9 d9 g9 0 b9 sky130_fd_pr__rf_nfet_01v8_lvt_aF02W0p84L0p15
v9d d9 0 1.80
v9g g9 0 0.90
v9b b9 0 0.0
x10 d10 g10 0 b10 sky130_fd_pr__rf_nfet_01v8_lvt_aF02W0p84L0p15
v10d d10 0 1.80
v10g g10 0 1.80
v10b b10 0 -0.90
x11 d11 g11 0 b11 sky130_fd_pr__rf_nfet_01v8_lvt_aF02W0p84L0p15
v11d d11 0 0.90
v11g g11 0 1.80
v11b b11 0 0.50
x12 d12 g12 0 b12 sky130_fd_pr__rf_nfet_01v8_lvt_aF02W0p84L0p15
v12d d12 0 1.80
v12g g12 0 0.0
v12b b12 0 0.0
x13 d13 g13 0 b13 sky130_fd_pr__rf_nfet_01v8_lvt_aF02W0p84L0p15
v13d d13 0 1.80
v13g g13 0 0.50
v13b b13 0 0.0
x14 0 g14 s14 b14 sky130_fd_pr__rf_nfet_01v8_lvt_aF02W0p84L0p15
v14s s14 0 1.80
v14g g14 0 3.30
v14b b14 0 0.0
.op
.end
