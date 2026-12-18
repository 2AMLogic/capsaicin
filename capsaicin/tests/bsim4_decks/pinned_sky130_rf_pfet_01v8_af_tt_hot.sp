* The pinned sky130 RF cells with series resistors: the five `aF` cells of `rf_pfet_01v8` at the
* `tt` corner and 125 C (docs/bsim4.md, the cells with series resistors). The entry
* point of the library carries them: `models/all.spice`, which `sky130.lib.spice` includes,
* includes `rf_pfet_01v8.pm3.spice`. Each cell puts a gate, a drain and a source resistor and
* three capacitors around the standard wrapper `pfet_01v8`, with two or four fingers of 0.84,
* 1.68, 3.00 or 5.00 um, the stress distances of the RF cells (`sa = sb = 0.265 um`,
* `sd = 0.28 um`) and its junction areas and perimeters; no diffusion squares. The card is an
* `rdsmod = 0` card, so the cell's resistors are the only terminal resistances. The model-card
* reader reports them and the harness solves the MOSFET's biases behind them: the channel
* current crosses the source resistor and, with the substrate current, the drain resistor, and
* the gate carries no direct current. The cells bin on the width per finger, which the oracle
* does under HSPICE compatibility alone, so the deck carries `* ngbehavior: hsa`. The MOSFET
* inside the cells is `msky130_fd_pr__pfet_01v8`, under the cell's call; the oracle prints both
* in lower case, as the observe line has them. The biases are those of the 1.8 V n-channel deck
* with the drain and gate sources negated and the body source positive for reverse body bias,
* cycling over the cells; the first cell is then taken at the other biases, and in reverse
* operation, its drain port at ground and its source port at the supply. Channel current and
* conductances use the docs/models.md tolerance and floors. The deck needs
* `CAPSAICIN_PDK_SKY130` and is skipped without it.
.lib "$CAPSAICIN_PDK_SKY130/models/sky130.lib.spice" tt
.temp 125
* observe: @m.x1.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x1.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x1.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x1.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x1.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x1.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x1.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x1.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x1.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x2.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x2.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x2.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x2.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x2.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x2.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[id] @m.x2.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x2.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x2.xsky130_fd_pr__rf_pfet_01v8_af02w5p00l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x3.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x3.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x3.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x3.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x3.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x3.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[id] @m.x3.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x3.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x3.xsky130_fd_pr__rf_pfet_01v8_af02w0p84l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x4.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x4.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x4.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x4.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x4.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x4.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x4.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x4.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x4.xsky130_fd_pr__rf_pfet_01v8_af04w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x5.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x5.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x5.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x5.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x5.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x5.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[id] @m.x5.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x5.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x5.xsky130_fd_pr__rf_pfet_01v8_af02w3p00l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x6.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x6.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x6.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x6.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x6.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x6.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x6.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x6.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x6.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x7.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x7.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x7.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x7.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x7.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x7.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x7.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x7.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x7.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x8.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x8.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x8.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x8.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x8.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x8.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x8.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x8.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x8.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x9.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x9.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x9.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x9.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x9.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x9.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x9.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x9.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x9.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x10.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x10.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x10.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x10.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x10.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x10.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x10.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x10.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x10.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x11.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x11.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x11.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x11.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x11.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x11.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x11.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x11.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x11.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs] @m.x12.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vth] @m.x12.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vgsteff] @m.x12.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdsat] @m.x12.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[vdseff] @m.x12.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[isub] @m.x12.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[id] @m.x12.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gm] @m.x12.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gds] @m.x12.xsky130_fd_pr__rf_pfet_01v8_af02w1p68l0p15.msky130_fd_pr__pfet_01v8[gmbs]
* ngbehavior: hsa
* reltol: 1e-3
x1 d1 g1 0 b1 sky130_fd_pr__rf_pfet_01v8_aF02W1p68L0p15
v1d d1 0 -0.05
v1g g1 0 -1.80
v1b b1 0 0.0
x2 d2 g2 0 b2 sky130_fd_pr__rf_pfet_01v8_aF02W5p00L0p15
v2d d2 0 -1.80
v2g g2 0 -1.80
v2b b2 0 0.0
x3 d3 g3 0 b3 sky130_fd_pr__rf_pfet_01v8_aF02W0p84L0p15
v3d d3 0 -1.80
v3g g3 0 -0.90
v3b b3 0 0.0
x4 d4 g4 0 b4 sky130_fd_pr__rf_pfet_01v8_aF04W1p68L0p15
v4d d4 0 -1.80
v4g g4 0 -1.80
v4b b4 0 0.90
x5 d5 g5 0 b5 sky130_fd_pr__rf_pfet_01v8_aF02W3p00L0p15
v5d d5 0 -0.90
v5g g5 0 -1.80
v5b b5 0 -0.50
x6 d6 g6 0 b6 sky130_fd_pr__rf_pfet_01v8_aF02W1p68L0p15
v6d d6 0 -1.80
v6g g6 0 0.0
v6b b6 0 0.0
x7 d7 g7 0 b7 sky130_fd_pr__rf_pfet_01v8_aF02W1p68L0p15
v7d d7 0 -1.80
v7g g7 0 -0.50
v7b b7 0 0.0
x8 d8 g8 0 b8 sky130_fd_pr__rf_pfet_01v8_aF02W1p68L0p15
v8d d8 0 -1.80
v8g g8 0 -1.80
v8b b8 0 0.0
x9 d9 g9 0 b9 sky130_fd_pr__rf_pfet_01v8_aF02W1p68L0p15
v9d d9 0 -1.80
v9g g9 0 -0.90
v9b b9 0 0.0
x10 d10 g10 0 b10 sky130_fd_pr__rf_pfet_01v8_aF02W1p68L0p15
v10d d10 0 -1.80
v10g g10 0 -1.80
v10b b10 0 0.90
x11 d11 g11 0 b11 sky130_fd_pr__rf_pfet_01v8_aF02W1p68L0p15
v11d d11 0 -0.90
v11g g11 0 -1.80
v11b b11 0 -0.50
x12 0 g12 s12 b12 sky130_fd_pr__rf_pfet_01v8_aF02W1p68L0p15
v12s s12 0 -1.80
v12g g12 0 -3.30
v12b b12 0 0.0
.op
.end
