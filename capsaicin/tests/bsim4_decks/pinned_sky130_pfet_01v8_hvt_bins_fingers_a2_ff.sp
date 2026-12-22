* The pinned sky130 `pfet_01v8_hvt` card at the `ff` corner and 27 C: the bins of
* `pinned_sky130_pfet_01v8_hvt_bins.sp` whose geometry-scaled `a2` is not positive on two fingers, each as
* `pinned_sky130_pfet_01v8_hvt_bins_fingers_ff.sp` takes an instance: at saturation bias
* (`Vds = -1.8 V`, `Vgs = -1.8 V`, `Vbs = 0 V`) with `nf = 2` and the stress distances of the first-bin
* deck (`sa = 0.3`, `sb = 0.6`, `sd = 0.4`, in micrometres), the width the total of the fingers.
* The oracle's parameter check warns and sets such an `a2` to 0.01, and the core does the same at the
* geometry the check confirms (`nonsaturation_zero.sp`). The three bins are 0.3888 by 0.1643, 0.4762 by
* 0.2121 and 0.4762 by 0.1643. The fingers deck leaves them out at every corner and temperature, since
* the oracle stops each at one of the seven at least, on `u0` or `vsat`, where the core refuses it by the
* same parameter (`finger_omissions.tsv`). This deck holds those the oracle solves at this corner and
* temperature: 0.3888 by 0.1643, 0.4762 by 0.2121 and 0.4762 by 0.1643; it stops none here.
* The seven decks of the family hold 13 instances between them.
* The MOSFET inside the wrapper is `msky130_fd_pr__pfet_01v8_hvt`.
* The sizes are in micrometres, as the library's `.option scale=1u` sets.
* The drain, gate and body sources are negated, as the main deck has them.
* Channel current and conductances use the docs/models.md tolerance and floors; the deck needs
* `CAPSAICIN_PDK_SKY130` and is skipped without it.
* observe: @m.x1.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x1.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x1.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x1.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x1.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x1.msky130_fd_pr__pfet_01v8_hvt[id] @m.x1.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x1.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x1.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x2.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x2.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x2.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x2.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x2.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x2.msky130_fd_pr__pfet_01v8_hvt[id] @m.x2.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x2.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x2.msky130_fd_pr__pfet_01v8_hvt[gmbs] @m.x3.msky130_fd_pr__pfet_01v8_hvt[vth] @m.x3.msky130_fd_pr__pfet_01v8_hvt[vgsteff] @m.x3.msky130_fd_pr__pfet_01v8_hvt[vdsat] @m.x3.msky130_fd_pr__pfet_01v8_hvt[vdseff] @m.x3.msky130_fd_pr__pfet_01v8_hvt[isub] @m.x3.msky130_fd_pr__pfet_01v8_hvt[id] @m.x3.msky130_fd_pr__pfet_01v8_hvt[gm] @m.x3.msky130_fd_pr__pfet_01v8_hvt[gds] @m.x3.msky130_fd_pr__pfet_01v8_hvt[gmbs]
* reltol: 1e-3
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" ff
.temp 27
x1 d1 g1 0 b1 sky130_fd_pr__pfet_01v8_hvt w=0.3888 l=0.1643 nf=2 sa=0.3 sb=0.6 sd=0.4
vd1 d1 0 -1.8
vg1 g1 0 -1.8
vb1 b1 0 0
x2 d2 g2 0 b2 sky130_fd_pr__pfet_01v8_hvt w=0.4762 l=0.2121 nf=2 sa=0.3 sb=0.6 sd=0.4
vd2 d2 0 -1.8
vg2 g2 0 -1.8
vb2 b2 0 0
x3 d3 g3 0 b3 sky130_fd_pr__pfet_01v8_hvt w=0.4762 l=0.1643 nf=2 sa=0.3 sb=0.6 sd=0.4
vd3 d3 0 -1.8
vg3 g3 0 -1.8
vb3 b3 0 0
.op
.end
